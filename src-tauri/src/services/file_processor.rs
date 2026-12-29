use std::fs;
use std::path::{Path, PathBuf};
use tracing::{info, warn};
use walkdir::WalkDir;

use ibuprofen_core::{ContentKind, VersionProfile};
use serde::{Deserialize, Serialize};

use super::registry::RegistryReader;

/// 一个可注入的「组件单元」= 内容类型 + 游戏版本目录。
///
/// 组件库按「类型 / 版本目录」两层组织（如 `mods/V_1_21_11/`、`config/V_1_20/`），
/// 每个「类型 + 版本目录」即一个可勾选的组件条目，版本目录名即网易 cache 目录名
/// （`V_1_??`），由它唯一确定游戏版本与加载器（Forge/NeoForge）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentItem {
    /// 内容类型目录名：`mods` / `config` / `resourcepacks`。
    pub kind: String,
    /// 游戏版本字符串，如 `"1.21.11"`。
    pub version: String,
    /// 网易 cache 覆盖目录名，如 `"V_1_21_11"`。
    pub cache_dir: String,
    /// 加载器：`forge` / `neoforge`。
    pub loader: String,
    /// 组件库内该版本目录的绝对路径。
    pub path: String,
    /// 目录内文件数量。
    pub file_count: u64,
    /// 目录总大小（字节）。
    pub size: u64,
}

pub struct FileProcessor;

impl FileProcessor {
    /// Get the components directory path
    pub fn get_components_directory() -> String {
        // Try to get from game path first
        if let Ok(game_path) = RegistryReader::get_netease_download_path() {
            let components_dir = PathBuf::from(&game_path).join("components");
            if components_dir.exists() {
                return components_dir.to_string_lossy().to_string();
            }
        }

        // Fallback to app directory
        let app_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));

        let components_dir = app_dir.join("components");
        components_dir.to_string_lossy().to_string()
    }

    /// Check or create components directory
    pub fn check_or_create_components_dir() -> bool {
        let components_dir = Self::get_components_directory();
        let dir = Path::new(&components_dir);
        if !dir.exists() {
            if let Err(e) = fs::create_dir_all(dir) {
                warn!("Failed to create components directory: {}", e);
                return false;
            }
        }
        true
    }

    /// 扫描组件库（类型 / 版本目录 两层结构）。
    ///
    /// 遍历 `components/{mods,config,resourcepacks}/V_1_??/`，每个「类型 + 版本目录」
    /// 生成一个 [`ComponentItem`]。版本目录名用 [`VersionProfile::from_cache_dir`] 反查，
    /// 无法识别的目录名（不是合法 `V_1_??`）会被跳过并告警。
    pub fn scan_components() -> Vec<ComponentItem> {
        let components_dir = Self::get_components_directory();
        let root = Path::new(&components_dir);

        let mut items = Vec::new();

        if !root.exists() {
            warn!("Components directory does not exist: {}", components_dir);
            return items;
        }

        for kind in ContentKind::all() {
            let kind_dir = root.join(kind.dir_name());
            if !kind_dir.is_dir() {
                continue;
            }

            for entry in WalkDir::new(&kind_dir)
                .min_depth(1)
                .max_depth(1)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let entry_path = entry.path();
                if !entry_path.is_dir() {
                    continue;
                }

                let dir_name = entry_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");

                match VersionProfile::from_cache_dir(dir_name) {
                    Ok(profile) => {
                        let (file_count, size) = Self::dir_stats(entry_path);
                        items.push(ComponentItem {
                            kind: kind.dir_name().to_string(),
                            version: profile.version.as_str().to_string(),
                            cache_dir: profile.cache_dir.to_string(),
                            loader: profile.loader.as_str().to_string(),
                            path: entry_path.to_string_lossy().to_string(),
                            file_count,
                            size,
                        });
                    }
                    Err(_) => {
                        warn!("跳过未知版本目录: {}", entry_path.display());
                    }
                }
            }
        }

        info!("Found {} components", items.len());
        items
    }

    /// 统计目录内文件数量与总大小。
    fn dir_stats(dir: &Path) -> (u64, u64) {
        let mut file_count = 0u64;
        let mut size = 0u64;
        for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            if entry.path().is_file() {
                if let Ok(meta) = entry.metadata() {
                    file_count += 1;
                    size += meta.len();
                }
            }
        }
        (file_count, size)
    }
}
