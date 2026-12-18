use superzip_core::{AppInfo, Capabilities};

/// App name, version and what this platform supports.
#[tauri::command]
fn app_info() -> AppInfo {
    superzip_core::app_info(env!("CARGO_PKG_VERSION"))
}

/// Features available on this platform. The UI hides Compact when false.
#[tauri::command]
fn capabilities() -> Capabilities {
    Capabilities::current()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info, capabilities])
        .run(tauri::generate_context!())
        .expect("error while running superzip");
}
