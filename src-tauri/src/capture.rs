use image::RgbaImage;
use screenshots::Screen;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClientRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
};
use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};
use windows_capture::window::Window as WgcWindow;

static SCREEN_CACHE: Mutex<Option<Vec<Screen>>> = Mutex::new(None);

fn cached_screens() -> Result<Vec<Screen>, String> {
    let mut cache = SCREEN_CACHE.lock().map_err(|e| e.to_string())?;
    if let Some(screens) = cache.as_ref() {
        return Ok(screens.clone());
    }
    let screens = Screen::all().map_err(|e| format!("falha ao listar telas: {e}"))?;
    *cache = Some(screens.clone());
    Ok(screens)
}

fn refresh_screens() -> Result<Vec<Screen>, String> {
    let screens = Screen::all().map_err(|e| format!("falha ao listar telas: {e}"))?;
    if let Ok(mut cache) = SCREEN_CACHE.lock() {
        *cache = Some(screens.clone());
    }
    Ok(screens)
}

struct EnumCtx {
    pid: u32,
    best: HWND,
    best_area: i64,
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = unsafe { &mut *(lparam.0 as *mut EnumCtx) };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == ctx.pid && unsafe { IsWindowVisible(hwnd) }.as_bool() {
        let mut rc = RECT::default();
        if unsafe { GetClientRect(hwnd, &mut rc) }.is_ok() {
            let area = i64::from(rc.right - rc.left) * i64::from(rc.bottom - rc.top);
            if area > ctx.best_area {
                ctx.best_area = area;
                ctx.best = hwnd;
            }
        }
    }
    BOOL(1)
}

pub fn find_window_by_pid(pid: u32) -> Option<HWND> {
    let mut ctx = EnumCtx {
        pid,
        best: HWND::default(),
        best_area: 0,
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_windows_proc),
            LPARAM(&mut ctx as *mut EnumCtx as isize),
        );
    }
    if ctx.best_area > 0 {
        Some(ctx.best)
    } else {
        None
    }
}

pub fn window_client_rect(hwnd: HWND) -> Option<(i32, i32, u32, u32)> {
    let mut rc = RECT::default();
    unsafe { GetClientRect(hwnd, &mut rc) }.ok()?;
    let mut pt = POINT { x: rc.left, y: rc.top };
    if !unsafe { ClientToScreen(hwnd, &mut pt) }.as_bool() {
        return None;
    }
    let w = (rc.right - rc.left).max(0) as u32;
    let h = (rc.bottom - rc.top).max(0) as u32;
    Some((pt.x, pt.y, w, h))
}

pub fn capture_dbd_window(pid: u32) -> Result<RgbaImage, String> {
    let hwnd = find_window_by_pid(pid)
        .ok_or("janela do DBD não encontrada (o jogo está minimizado?)")?;

    if WGC_FAILURES.load(Ordering::Relaxed) < WGC_MAX_FAILURES {
        match capture_window_wgc(hwnd) {
            Ok(img) => {
                WGC_FAILURES.store(0, Ordering::Relaxed);
                return Ok(img);
            }
            Err(e) => {
                let failures = WGC_FAILURES.fetch_add(1, Ordering::Relaxed) + 1;
                if failures >= WGC_MAX_FAILURES {
                    eprintln!("WGC desabilitado após {failures} falhas ({e}) — usando captura de tela");
                } else {
                    eprintln!("captura WGC falhou ({e}) — tentando captura de tela");
                }
            }
        }
    }

    let (wx, wy, ww, wh) =
        window_client_rect(hwnd).ok_or("falha ao obter dimensões da janela do DBD")?;
    if ww < 100 || wh < 100 {
        return Err(format!("janela do DBD pequena demais ({ww}x{wh})"));
    }

    match capture_window_area(&cached_screens()?, wx, wy, ww, wh) {
        Ok(img) => Ok(img),
        Err(first_err) => {
            let screens = refresh_screens().map_err(|_| first_err.clone())?;
            capture_window_area(&screens, wx, wy, ww, wh).map_err(|_| first_err)
        }
    }
}

static WGC_FAILURES: AtomicU32 = AtomicU32::new(0);
const WGC_MAX_FAILURES: u32 = 2;

struct OneShot {
    tx: Mutex<Option<mpsc::Sender<Result<RgbaImage, String>>>>,
}

impl GraphicsCaptureApiHandler for OneShot {
    type Flags = mpsc::Sender<Result<RgbaImage, String>>;
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self {
            tx: Mutex::new(Some(ctx.flags)),
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let result = (|| {
            let buf = frame
                .buffer_without_title_bar()
                .map_err(|e| format!("frame WGC: {e}"))?;
            let (w, h) = (buf.width(), buf.height());
            let mut owned = Vec::new();
            let data = buf.as_nopadding_buffer(&mut owned);
            RgbaImage::from_raw(w, h, data.to_vec())
                .filter(|img| img.width() >= 100 && img.height() >= 100)
                .ok_or_else(|| format!("frame WGC com dimensões inválidas ({w}x{h})"))
        })();
        if let Ok(mut guard) = self.tx.lock() {
            if let Some(tx) = guard.take() {
                let _ = tx.send(result);
            }
        }
        control.stop();
        Ok(())
    }
}

fn capture_window_wgc(hwnd: HWND) -> Result<RgbaImage, String> {
    if unsafe { IsIconic(hwnd) }.as_bool() {
        return Err("janela do DBD minimizada".into());
    }
    let (tx, rx) = mpsc::channel();
    let settings = Settings::new(
        WgcWindow::from_raw_hwnd(hwnd.0 as _),
        CursorCaptureSettings::WithoutCursor,
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Default,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        ColorFormat::Rgba8,
        tx,
    );
    let session = std::thread::spawn(move || OneShot::start(settings).map_err(|e| format!("{e:?}")));
    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(result) => match session.join() {
            Ok(Ok(())) => result,
            Ok(Err(e)) => Err(format!("sessão WGC: {e}")),
            Err(_) => Err("thread da sessão WGC panicou".into()),
        },
        Err(_) => Err("timeout na captura WGC (janela sem frames)".into()),
    }
}

fn capture_window_area(
    screens: &[Screen],
    wx: i32,
    wy: i32,
    ww: u32,
    wh: u32,
) -> Result<RgbaImage, String> {
    let screen = screens
        .iter()
        .filter_map(|s| {
            let d = &s.display_info;
            let ix = (wx + ww as i32).min(d.x + d.width as i32) - wx.max(d.x);
            let iy = (wy + wh as i32).min(d.y + d.height as i32) - wy.max(d.y);
            (ix > 0 && iy > 0).then_some((s, i64::from(ix) * i64::from(iy)))
        })
        .max_by_key(|(_, area)| *area)
        .map(|(s, _)| s)
        .ok_or("janela do DBD fora de qualquer tela")?;

    let d = &screen.display_info;
    let shot = screen
        .capture_area(wx - d.x, wy - d.y, ww, wh)
        .map_err(|e| format!("falha ao capturar área da janela: {e}"))?;
    if shot.width() < 100 || shot.height() < 100 {
        return Err("recorte da janela fora da tela".into());
    }
    Ok(shot)
}
