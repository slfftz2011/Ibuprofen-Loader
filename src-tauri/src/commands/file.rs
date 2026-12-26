use crate::services::file_processor::FileProcessor;
use serde::{Deserialize, Serialize};

/// 组件以普通文件夹形式存放于 components 目录下，每个子文件夹即一个组件。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentInfo {
    pub name: String,
    pub path: String,
    pub size: u64,
}

#[tauri::command]
pub async fn scan_components() -> Result<Vec<ComponentInfo>, String> {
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
