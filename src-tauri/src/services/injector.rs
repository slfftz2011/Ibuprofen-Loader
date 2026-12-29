use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use tracing::{info, warn};

use ibuprofen_core::{ContentKind, GamePaths, GameVersion, VersionProfile};
use walkdir::WalkDir;

use crate::services::netease_mod::NeteaseModResolver;

/// 一次注入的目标条目：内容类型 + 组件库内的源目录。
#[derive(Debug, Clone)]
pub struct InjectEntry {
    pub kind: ContentKind,
    pub source: PathBuf,
}

/// 注入结果报告。
#[derive(Debug, Clone)]
pub struct InjectReport {
    pub target_version: String,
    pub cache_dir: String,
    pub loader: String,
    pub copied_files: u64,
    pub removed_official_mods: u64,
    /// 已写入的第三方网易 mod jar 名（未注入 mods 时为 [`None`]）。
    pub netease_mod: Option<String>,
}

/// cache 注入器。
///
/// 把用户勾选的组件写入 `cache\game\V_1_??\{mods,config,resourcepacks}`，网易启动器在
/// 进入对应版本时会把该目录整体覆盖到 `.minecraft`，因此**无需卡 timing 等待游戏启动**，
/// 也无需直接复制文件夹到游戏目录。
///
/// 注入 mods 时额外执行「官方 mod 替换」：把第三方联机 mod（如 `12111@3@16.jar`）写入
/// cache 覆盖目录的 `mods`，并删除目标 `.minecraft\mods` 里网易官方强装 mod（`@0`）。
///
/// forge 与 neoforge 的差异由 [`VersionProfile`]（`V_1_??` → 版本 → 加载器）唯一决定。
pub struct Injector;

impl Injector {
    pub fn new() -> Self {
        Self
    }

    /// 执行 cache 注入。
    ///
    /// # 参数
    /// - `download_root`：注册表 `DownloadPath`（指向 `\MCLDownload` 根目录）。
    /// - `version`：目标游戏版本。
    /// - `entries`：勾选的组件（内容类型 + 源目录）。
    /// - `builtin_mods_dir`：安装包内置第三方 mod 资源目录（`$RESOURCE/netease-mods`）。
    /// - `download_cache_dir`：第三方 mod 下载缓存目录（`<app_data_dir>/netease-mods`）。
    pub async fn inject(
        &self,
        download_root: &str,
        version: GameVersion,
        entries: &[InjectEntry],
        builtin_mods_dir: &Path,
        download_cache_dir: &Path,
    ) -> Result<InjectReport> {
        let profile = VersionProfile::of(version);
        let paths = GamePaths::new(download_root);

        let mut copied_files = 0u64;

        for entry in entries {
            let source = &entry.source;
            if !source.is_dir() {
                warn!("组件源目录不存在，跳过: {}", source.display());
                continue;
            }

            let dest = paths.cache_override_kind_dir(&profile, entry.kind);
            copied_files += Self::copy_dir_contents(source, &dest).with_context(|| {
                format!("复制 {} 到 {} 失败", source.display(), dest.display())
            })?;
            info!(
                "已注入 {} -> {}",
                source.display(),
                dest.display()
            );
        }

        // 替换网易官方强装 mod（`@0`）为第三方联机 mod：
        // 1) 把第三方 mod jar 写入 `cache\game\V_1_??\mods`，随启动器覆盖注入；
        // 2) 删除目标 `.minecraft\mods` 里的官方 `@0` mod，防止其优先加载。
        let mut netease_mod = None;
        let mut removed_official_mods = 0u64;
        if entries.iter().any(|e| e.kind == ContentKind::Mods) {
            let jar_path =
                NeteaseModResolver::resolve(&profile, builtin_mods_dir, download_cache_dir)
                    .await
                    .context("解析第三方网易 mod 失败")?;
            let dest_mods = paths.cache_override_mods_dir(&profile);
            Self::copy_file(&jar_path, &dest_mods)
                .context("写入第三方网易 mod 失败")?;
            netease_mod = Some(profile.mod_jar.to_string());
            info!(
                "已写入第三方网易 mod: {} -> {}",
                jar_path.display(),
                dest_mods.display()
            );

            let mods_dir = paths.mods_dir(profile.loader);
            removed_official_mods = Self::remove_official_mods(&mods_dir);
        }

        Ok(InjectReport {
            target_version: version.as_str().to_string(),
            cache_dir: profile.cache_dir.to_string(),
            loader: profile.loader.as_str().to_string(),
            copied_files,
            removed_official_mods,
            netease_mod,
        })
    }

    /// 复制单个文件到目标目录（保留原文件名）。
    fn copy_file(src: &Path, dest_dir: &Path) -> Result<()> {
        fs::create_dir_all(dest_dir)?;
        let file_name = src
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("无效文件路径: {}", src.display()))?;
        fs::copy(src, dest_dir.join(file_name))?;
        Ok(())
    }

    /// 把源目录内容复制到目标目录（合并，同名覆盖），返回复制的文件数。
    fn copy_dir_contents(src: &Path, dest: &Path) -> Result<u64> {
        fs::create_dir_all(dest)?;

        let mut count = 0u64;
        for entry in WalkDir::new(src)
            .min_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let src_path = entry.path();
            let rel = src_path.strip_prefix(src).unwrap();
            let dest_path = dest.join(rel);

            if src_path.is_dir() {
                fs::create_dir_all(&dest_path)?;
            } else {
                fs::copy(src_path, &dest_path)?;
                count += 1;
            }
        }

        Ok(count)
    }

    /// 删除目录内所有网易官方强装 mod（`@0` 结尾的 `.jar`），返回删除数量。
    fn remove_official_mods(mods_dir: &Path) -> u64 {
        if !mods_dir.is_dir() {
            return 0;
        }

        // is_official_mod 的判定与具体版本无关，取任意 profile 即可。
        let profile = VersionProfile::of(GameVersion::latest());
        let mut removed = 0u64;

        for entry in WalkDir::new(mods_dir)
            .min_depth(1)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.path().is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if profile.is_official_mod(&name) {
                if fs::remove_file(entry.path()).is_ok() {
                    removed += 1;
                    info!("已删除官方强装 mod: {}", entry.path().display());
                }
            }
        }

        removed
    }
}
