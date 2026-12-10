//! The mobile shell: one WebView. The real app is server-rendered, so this crate
//! only owns a launcher page (where the server URL lives) and the window.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running spotify_rust");
}
