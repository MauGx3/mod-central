mod catalogue;
mod commands;
mod lists;
mod manual;
mod matching;
pub mod model;
pub mod scan;

pub fn run() {
    let result = tauri::Builder::default()
        // Links open only through the `open_link` command, never from the webview.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            commands::get_library,
            commands::refresh_lists,
            commands::add_game,
            commands::remove_game,
            commands::open_link,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("Mod Central could not start: {error}");
        std::process::exit(1);
    }
}
