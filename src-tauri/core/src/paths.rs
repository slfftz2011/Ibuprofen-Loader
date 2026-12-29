//! 网易我的世界目录结构解析。
//!
//! 网易版存在两套游戏实例目录（依据 Koud-Wind 的 `删除网易强装模组.bat` 与 README）：
//!
//! - **Forge**（1.21.0 及以前）：`<DownloadPath>\Game\.minecraft\`
//! - **NeoForge**（1.21.8 起）：`<DownloadPath 的父目录>\netease_minecraft_neoforge\`
//!   —— 该目录与 `MCLDownload` 平级、位于其父目录下，且**本身即实例根目录**（直接含
//!   `mods`/`config`/`logs`），无 `.minecraft` 子层。
//!
//! 其中 `<DownloadPath>` 为注册表 `HKCU\Software\Netease\MCLauncher\DownloadPath`，指向
//! `\MCLDownload` 根目录。
//!
//! 另有「cache 覆盖漏洞」：`<DownloadPath>\cache\game\V_1_??\` 内的文件会在进入对应版本时
//! 被启动器自动覆盖到游戏目录，是比直接复制更可靠的注入通道。

use std::path::{Path, PathBuf};

use crate::content::ContentKind;
use crate::version::{ModLoader, VersionProfile};

/// 网易我的世界目录结构。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamePaths {
    /// 下载根目录（注册表 `DownloadPath`，指向 `\MCLDownload`）。
    download_root: PathBuf,
}

impl GamePaths {
    /// 以给定的下载根目录构造目录结构。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::GamePaths;
    ///
    /// let paths = GamePaths::new("MCLDownload");
    /// assert_eq!(
    ///     paths.forge_minecraft_dir(),
    ///     std::path::Path::new("MCLDownload").join("Game").join(".minecraft")
    /// );
    /// ```
    pub fn new(download_root: impl Into<PathBuf>) -> Self {
        Self {
            download_root: download_root.into(),
        }
    }

    /// 下载根目录。
    pub fn download_root(&self) -> &Path {
        &self.download_root
    }

    /// Forge 版 `.minecraft` 目录：`<root>\Game\.minecraft`。
    pub fn forge_minecraft_dir(&self) -> PathBuf {
        self.download_root.join("Game").join(".minecraft")
    }

    /// NeoForge 版实例目录（等价于 `.minecraft`）：`<root 父目录>\netease_minecraft_neoforge`。
    ///
    /// 网易 NeoForge 版（1.21.8 起）的实例目录位于下载根目录 `MCLDownload` 的**父目录**下、
    /// 与其平级（例如 `D:\MCLDownload` → `D:\netease_minecraft_neoforge`），而不是在
    /// `MCLDownload` 内部；且该目录本身即实例根目录（直接含 `mods`/`config`/`logs`），
    /// 无 `.minecraft` 子层。
    pub fn neoforge_minecraft_dir(&self) -> PathBuf {
        self.download_root
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.join("netease_minecraft_neoforge"))
            .unwrap_or_else(|| PathBuf::from("netease_minecraft_neoforge"))
    }

    /// 按加载器返回对应 `.minecraft` 目录。
    pub fn minecraft_dir(&self, loader: ModLoader) -> PathBuf {
        match loader {
            ModLoader::Forge => self.forge_minecraft_dir(),
            ModLoader::NeoForge => self.neoforge_minecraft_dir(),
        }
    }

    /// 按加载器返回对应 `mods` 目录。
    pub fn mods_dir(&self, loader: ModLoader) -> PathBuf {
        self.minecraft_dir(loader).join("mods")
    }

    /// `cache\game` 目录：`<root>\cache\game`。
    pub fn cache_game_dir(&self) -> PathBuf {
        self.download_root.join("cache").join("game")
    }

    /// 某版本的 cache 覆盖目录：`<root>\cache\game\V_1_??`。
    pub fn cache_override_dir(&self, profile: &VersionProfile) -> PathBuf {
        self.cache_game_dir().join(profile.cache_dir)
    }

    /// 某版本在 cache 覆盖目录下的 `mods` 子目录（注入目标）。
    pub fn cache_override_mods_dir(&self, profile: &VersionProfile) -> PathBuf {
        self.cache_override_dir(profile).join("mods")
    }

    /// 某版本在 cache 覆盖目录下、指定内容类型的子目录（注入目标）。
    ///
    /// 三类内容（`mods` / `config` / `resourcepacks`）均通过 cache 覆盖通道注入，
    /// 目录名与游戏目录同名，随启动器整体覆盖到对应 `.minecraft`。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::{ContentKind, GamePaths, GameVersion, VersionProfile};
    ///
    /// let paths = GamePaths::new("MCLDownload");
    /// let profile = VersionProfile::of(GameVersion::V1_21_11);
    /// assert_eq!(
    ///     paths.cache_override_kind_dir(&profile, ContentKind::Config),
    ///     paths.cache_override_dir(&profile).join("config")
    /// );
    /// ```
    pub fn cache_override_kind_dir(&self, profile: &VersionProfile, kind: ContentKind) -> PathBuf {
        self.cache_override_dir(profile).join(kind.dir_name())
    }
}
