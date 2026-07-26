use image::RgbaImage;
use std::sync::{Mutex, OnceLock};
use windows::core::Interface;
use windows::Graphics::Imaging::{BitmapBufferAccessMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Win32::System::WinRT::IMemoryBufferByteAccess;

#[derive(Clone, Debug)]
pub struct OcrLineBox {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn to_software_bitmap(img: &RgbaImage) -> Result<SoftwareBitmap, String> {
    let (w, h) = img.dimensions();
    let rgba = img.as_raw();

    let bitmap = SoftwareBitmap::Create(BitmapPixelFormat::Bgra8, w as i32, h as i32)
        .map_err(|e| format!("falha ao criar SoftwareBitmap: {e}"))?;

    {
        let bitmap_buffer = bitmap
            .LockBuffer(BitmapBufferAccessMode::Write)
            .map_err(|e| format!("LockBuffer falhou: {e}"))?;
        let reference = bitmap_buffer
            .CreateReference()
            .map_err(|e| format!("CreateReference falhou: {e}"))?;
        let access: IMemoryBufferByteAccess = reference
            .cast()
            .map_err(|e| format!("IMemoryBufferByteAccess falhou: {e}"))?;

        let mut ptr = std::ptr::null_mut::<u8>();
        let mut capacity = 0u32;
        unsafe {
            access
                .GetBuffer(&mut ptr, &mut capacity)
                .map_err(|e| format!("GetBuffer falhou: {e}"))?;
        }
        if ptr.is_null() {
            return Err("buffer do SoftwareBitmap nulo".into());
        }

        let desc = bitmap_buffer
            .GetPlaneDescription(0)
            .map_err(|e| format!("GetPlaneDescription falhou: {e}"))?;
        let stride = desc.Stride as usize;
        let row_bytes = (w * 4) as usize;
        let needed = desc.StartIndex as usize + (h as usize - 1) * stride + row_bytes;
        if needed > capacity as usize {
            return Err("buffer do SoftwareBitmap menor que o esperado".into());
        }

        for row in 0..h as usize {
            let dst = unsafe { ptr.add(desc.StartIndex as usize + row * stride) };
            let src = &rgba[row * row_bytes..(row + 1) * row_bytes];
            let dst_row = unsafe { std::slice::from_raw_parts_mut(dst, row_bytes) };
            for (s, d) in src.chunks_exact(4).zip(dst_row.chunks_exact_mut(4)) {
                d[0] = s[2];
                d[1] = s[1];
                d[2] = s[0];
                d[3] = s[3];
            }
        }
    }

    Ok(bitmap)
}

fn ocr_engine() -> Result<OcrEngine, String> {
    static ENGINE: OnceLock<OcrEngine> = OnceLock::new();
    if let Some(e) = ENGINE.get() {
        return Ok(e.clone());
    }
    let created = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("OCR indisponível (idiomas do perfil): {e}"))?;
    Ok(ENGINE.get_or_init(|| created.clone()).clone())
}

static OCR_LOCK: Mutex<()> = Mutex::new(());

pub fn recognize(img: &RgbaImage) -> Result<Vec<OcrLineBox>, String> {
    let engine = ocr_engine()?;

    let (w, h) = img.dimensions();
    let max_dim = OcrEngine::MaxImageDimension().map_err(|e| e.to_string())?;
    let (bitmap, sx, sy) = if w > max_dim || h > max_dim {
        let scale = f64::from(max_dim) / f64::from(w.max(h));
        let nw = ((w as f64 * scale).round() as u32).max(1);
        let nh = ((h as f64 * scale).round() as u32).max(1);
        let resized = image::imageops::resize(img, nw, nh, image::imageops::FilterType::Triangle);
        (
            to_software_bitmap(&resized)?,
            w as f32 / nw as f32,
            h as f32 / nh as f32,
        )
    } else {
        (to_software_bitmap(img)?, 1.0, 1.0)
    };

    let result = {
        let _guard = OCR_LOCK.lock().map_err(|e| e.to_string())?;
        engine
            .RecognizeAsync(&bitmap)
            .map_err(|e| format!("falha ao iniciar OCR: {e}"))?
            .get()
            .map_err(|e| format!("falha no OCR: {e}"))?
    };

    let lines = result.Lines().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for i in 0..lines.Size().map_err(|e| e.to_string())? {
        let line = lines.GetAt(i).map_err(|e| e.to_string())?;
        let words = line.Words().map_err(|e| e.to_string())?;
        let mut parts = Vec::new();
        let (mut x0, mut y0, mut x1, mut y1) =
            (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for j in 0..words.Size().map_err(|e| e.to_string())? {
            let word = words.GetAt(j).map_err(|e| e.to_string())?;
            let rect = word.BoundingRect().map_err(|e| e.to_string())?;
            x0 = x0.min(rect.X);
            y0 = y0.min(rect.Y);
            x1 = x1.max(rect.X + rect.Width);
            y1 = y1.max(rect.Y + rect.Height);
            let text = word.Text().map_err(|e| e.to_string())?.to_string();
            if !text.trim().is_empty() {
                parts.push(text);
            }
        }
        if parts.is_empty() {
            continue;
        }
        out.push(OcrLineBox {
            text: parts.join(" "),
            x: x0 * sx,
            y: y0 * sy,
            w: (x1 - x0) * sx,
            h: (y1 - y0) * sy,
        });
    }
    Ok(out)
}
