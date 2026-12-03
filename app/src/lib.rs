pub mod catalog;
pub mod commands;
pub mod db;

/// Starts the desktop app. Domain modules are registered here as they land.
pub fn run() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::app_info])
        .run(tauri::generate_context!());
    if let Err(err) = result {
        eprintln!("resona failed to start: {err}");
        std::process::exit(1);
    }
}
