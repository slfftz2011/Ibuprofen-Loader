// Main entry point for Tauri application
mod commands;
mod models;
mod services;
mod utils;

use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn setup_logging() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        ))
        .init();
}

/// 启动前检测 WebView2 运行时（仅 Windows）。
///
/// 缺失时弹出中文提示框引导安装并退出，避免 WebView2Loader 弹出英文报错。
/// 非 Windows 平台为空操作。
pub fn ensure_webview2_runtime() {
    #[cfg(target_os = "windows")]
    {
        if !crate::services::webview2::is_webview2_available() {
            let open_download = crate::services::webview2::show_missing_runtime_dialog();
            if open_download {
                crate::services::webview2::open_download_page();
            }
            std::process::exit(1);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    setup_logging();
    info!("Starting Ibuprofen Loader v3.0.0");
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            // Registry commands
            commands::registry::get_netease_download_path,
            // Network commands
            commands::network::check_connection_status,
            commands::network::check_website_reachable,
            // File processor commands
            commands::file::scan_components,
            commands::file::get_components_directory,
            commands::file::check_or_create_components_dir,
            // Injector commands
            commands::injection::inject_components,
            // MCIM commands
            commands::mcim::mcim_search,
            commands::mcim::mcim_versions,
            commands::mcim::mcim_download,
            // URL commands
            commands::url::open_url,
            // System commands
            commands::system::get_app_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
