use std::fs;
use std::path::{Path, PathBuf};
use tracing::{info, warn};
use walkdir::WalkDir;

use super::registry::RegistryReader;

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

    /// Scan all component folders directly under the components directory.
    ///
    /// Each immediate subdirectory is treated as a single component. A component
    /// folder may contain `list.json` plus `mods` / `config` / `resourcepacks`
    /// subdirectories, which are consumed by the injection flow as-is.
    pub fn scan_components() -> Vec<crate::commands::file::ComponentInfo> {
        let components_dir = Self::get_components_directory();
        let path = Path::new(&components_dir);

        let mut components = Vec::new();

        if !path.exists() {
            warn!("Components directory does not exist: {}", components_dir);
            return components;
        }

        for entry in WalkDir::new(path)
            .min_depth(1)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let entry_path = entry.path();
            if entry_path.is_dir() {
                let name = entry_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown")
                    .to_string();
                let size = Self::dir_size(entry_path);

                components.push(crate::commands::file::ComponentInfo {
                    name,
                    path: entry_path.to_string_lossy().to_string(),
                    size,
                });
            }
        }

        info!("Found {} components", components.len());
        components
    }

    /// Recursively sum the size of all files under a directory.
    fn dir_size(dir: &Path) -> u64 {
        WalkDir::new(dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.metadata().ok().map(|m| m.len()))
            .sum()
    }
}
