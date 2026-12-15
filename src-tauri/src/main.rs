// Unter Windows kein zusätzliches Konsolenfenster.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // WebKitGTK zeigt mit NVIDIA-Treibern unter Wayland oft nur ein leeres
    // Fenster; ohne DMA-BUF-Renderer läuft es überall.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    party_roulette_lib::run()
}
