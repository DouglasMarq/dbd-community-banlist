
use dbd_banlist_lib::capture;

fn main() {
    let pid: u32 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .expect("uso: capture-wgc <pid> [saida.png]");
    let out = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "capture-wgc.png".to_string());

    match capture::capture_dbd_window(pid) {
        Ok(img) => {
            println!("capturado {}x{} -> {out}", img.width(), img.height());
            img.save(&out).expect("falha ao salvar PNG");
        }
        Err(e) => {
            eprintln!("captura falhou: {e}");
            std::process::exit(1);
        }
    }
}
