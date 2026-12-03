pub mod catalog;
pub mod db;

/// Starts the desktop app. Domain modules are registered here as they land.
pub fn run() {
    if let Err(err) = tauri::Builder::default().run(tauri::generate_context!()) {
        eprintln!("resona failed to start: {err}");
        std::process::exit(1);
    }
}
