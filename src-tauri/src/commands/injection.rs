use std::path::PathBuf;

use ibuprofen_core::{ContentKind, GameVersion};
use serde::{Deserialize, Serialize};
use tauri::Manager;

use crate::services::injector::{InjectEntry, Injector};

/// 注入请求：目标版本 + 勾选的组件。
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InjectRequest {
    /// 网易下载根目录（注册表 `DownloadPath`，指向 `\MCLDownload`）。
    pub download_root: String,
    /// 目标游戏版本字符串，如 `"1.21.11"`。
    pub version: String,
    /// 用户勾选的组件。
    pub components: Vec<SelectedComponent>,
}

/// 勾选的单个组件：内容类型 + 组件库内源目录。
#[derive(Debug, Serialize, Deserialize)]
pub struct SelectedComponent {
    /// 内容类型：`mods` / `config` / `resourcepacks`。
    pub kind: String,
    /// 组件库内该版本目录的绝对路径。
    pub path: String,
}

/// 注入结果。
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InjectResult {
    pub success: bool,
    pub message: String,
    pub target_version: Option<String>,
    pub cache_dir: Option<String>,
    pub loader: Option<String>,
    pub copied_files: u64,
    pub removed_official_mods: u64,
    /// 已替换的第三方网易 mod jar 名（未注入 mods 时为 `None`）。
    pub netease_mod: Option<String>,
}

#[tauri::command]
pub async fn inject_components(
    app: tauri::AppHandle,
    request: InjectRequest,
) -> Result<InjectResult, String> {
    let version = GameVersion::parse(&request.version).map_err(|e| e.to_string())?;

    let mut entries: Vec<InjectEntry> = Vec::with_capacity(request.components.len());
    for c in &request.components {
        let kind =
            ContentKind::parse(&c.kind).ok_or_else(|| format!("未知内容类型: {}", c.kind))?;
        entries.push(InjectEntry {
            kind,
            source: PathBuf::from(&c.path),
        });
    }

    if entries.is_empty() {
        return Err("未勾选任何组件".to_string());
    }

    // 安装包内置资源目录（`$RESOURCE/netease-mods`）与下载缓存目录。
    let resource_dir = app.path().resource_dir().map_err(|e| e.to_string())?;
    let builtin_mods_dir = resource_dir.join("netease-mods");
    let download_cache_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("netease-mods");

    let injector = Injector::new();
    match injector
        .inject(
            &request.download_root,
            version,
            &entries,
            &builtin_mods_dir,
            &download_cache_dir,
        )
        .await
    {
        Ok(report) => {
            let mut message = format!(
                "已注入 {} 个文件到 cache\\game\\{}（{}）",
                report.copied_files, report.cache_dir, report.loader
            );
            if let Some(jar) = &report.netease_mod {
                message.push_str(&format!("，官方联机 mod 已替换为 {}", jar));
            }
            Ok(InjectResult {
                success: true,
                message,
                target_version: Some(report.target_version),
                cache_dir: Some(report.cache_dir),
                loader: Some(report.loader),
                copied_files: report.copied_files,
                removed_official_mods: report.removed_official_mods,
                netease_mod: report.netease_mod,
            })
        }
        Err(e) => Err(e.to_string()),
    }
}
