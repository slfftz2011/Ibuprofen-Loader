#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    ibuprofen_loader_lib::ensure_webview2_runtime();
    ibuprofen_loader_lib::run()
}
