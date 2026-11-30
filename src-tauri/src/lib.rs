pub mod claude;
pub mod config;
pub mod github;
pub mod media;
pub mod peek;
pub mod server;
pub mod weather;
pub mod winapi;

use tauri::{Manager, PhysicalPosition};

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let win = app.get_webview_window("island").expect("island window");
            if let Some(mon) = win.primary_monitor()? {
                let size = win.outer_size()?;
                let x = mon.position().x + (mon.size().width as i32 - size.width as i32) / 2;
                win.set_position(PhysicalPosition::new(x, mon.position().y))?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running shura");
}
