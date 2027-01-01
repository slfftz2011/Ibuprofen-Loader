//! MCIM / Modrinth 资源获取相关命令。

use crate::services::file_processor::FileProcessor;
use crate::services::mcim::{McimClient, McimVersion, SearchResponse};
use ibuprofen_core::{ContentKind, VersionProfile};

/// 搜索模组。
#[tauri::command]
pub async fn mcim_search(query: String, limit: Option<usize>) -> Result<SearchResponse, String> {
    let client = McimClient::new().map_err(|e| e.to_string())?;
    client
        .search(&query, limit.unwrap_or(20).clamp(1, 100))
        .await
        .map_err(|e| e.to_string())
}

/// 获取项目版本列表。
#[tauri::command]
pub async fn mcim_versions(slug: String) -> Result<Vec<McimVersion>, String> {
    let client = McimClient::new().map_err(|e| e.to_string())?;
    client.versions(&slug).await.map_err(|e| e.to_string())
}

/// 下载模组文件到组件库 `components/mods/<cache_dir>/`，返回落地后的绝对路径。
///
/// `cache_dir` 必须是合法的网易版本目录名（如 `V_1_21_11`），用于确定目标版本目录；
/// `filename` 为版本信息里的文件名，内部会做路径安全校验。
#[tauri::command]
pub async fn mcim_download(
    url: String,
    filename: String,
    cache_dir: String,
) -> Result<String, String> {
    // 安全校验：cache_dir 必须是合法版本目录名，防止路径穿越。
    let profile = VersionProfile::from_cache_dir(&cache_dir)
        .map_err(|e| format!("非法的版本目录名: {e}"))?;
    validate_filename(&filename)?;

    let components_dir = FileProcessor::get_components_directory();
    let dest_dir = std::path::Path::new(&components_dir)
        .join(ContentKind::Mods.dir_name())
        .join(profile.cache_dir);

    let client = McimClient::new().map_err(|e| e.to_string())?;
    let path = client
        .download(&url, &filename, &dest_dir)
        .await
        .map_err(|e| e.to_string())?;

    Ok(path.to_string_lossy().to_string())
}

/// 校验下载文件名不包含路径分隔符或路径穿越片段。
fn validate_filename(filename: &str) -> Result<(), String> {
    if filename.is_empty()
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
        || filename.contains(':')
    {
        return Err(format!("非法的文件名: {filename}"));
    }
    Ok(())
}
