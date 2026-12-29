use crate::services::file_processor::FileProcessor;

/// 组件单元（类型 + 版本目录），直接复用 service 层定义作为 IPC 返回类型。
pub use crate::services::file_processor::ComponentItem;

#[tauri::command]
pub async fn scan_components() -> Result<Vec<ComponentItem>, String> {
    Ok(FileProcessor::scan_components())
}

#[tauri::command]
pub async fn get_components_directory() -> Result<String, String> {
    Ok(FileProcessor::get_components_directory())
}

#[tauri::command]
pub async fn check_or_create_components_dir() -> Result<bool, String> {
    Ok(FileProcessor::check_or_create_components_dir())
}
