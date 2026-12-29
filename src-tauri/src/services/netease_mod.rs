//! 第三方网易 mod（LAN 联机 / 服务器对接）的本地解析与下载。
//!
//! 第三方 mod 由 [Koud-Wind/Netease-minecraft-LAN-connects-to-Server] 提供，每个网易版本
//! 对应一个 jar（如 `12111@3@16.jar`），用于替换网易官方强装 mod（`@0`）以实现局域网联机
//! 到自定义服务器。
//!
//! 解析顺序（内置优先，下载兜底）：
//! 1. 安装包内置资源（`$RESOURCE/netease-mods/<jar>`）；
//! 2. 本地下载缓存（`<app_data_dir>/netease-mods/<jar>`）；
//! 3. 从 GitHub 下载对应版本 jar 到缓存目录。
//!
//! [Koud-Wind/Netease-minecraft-LAN-connects-to-Server]: https://github.com/Koud-Wind/Netease-minecraft-LAN-connects-to-Server

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use ibuprofen_core::VersionProfile;
use tracing::info;

/// 第三方 mod 解析器。
pub struct NeteaseModResolver;

impl NeteaseModResolver {
    /// 解析某版本第三方 mod jar 的本地绝对路径。
    ///
    /// 按「内置资源 → 下载缓存 → 网络下载」依次尝试，返回一个可读取的 jar 文件路径。
    ///
    /// # 参数
    /// - `profile`：目标版本档案（含 `mod_jar` 文件名）。
    /// - `builtin_dir`：安装包内置资源目录（`$RESOURCE/netease-mods`）。
    /// - `cache_dir`：下载缓存目录（`<app_data_dir>/netease-mods`）。
    pub async fn resolve(
        profile: &VersionProfile,
        builtin_dir: &Path,
        cache_dir: &Path,
    ) -> Result<PathBuf> {
        let jar = profile.mod_jar;

        let builtin = builtin_dir.join(jar);
        if builtin.is_file() {
            return Ok(builtin);
        }

        let cached = cache_dir.join(jar);
        if cached.is_file() {
            return Ok(cached);
        }

        let url = profile.netease_mod_url();
        info!("内置 jar 缺失，从网络下载第三方 mod: {}", url);
        Self::download(&url, &cached).await?;
        Ok(cached)
    }

    /// 下载 jar 到本地目标路径（必要时创建父目录）。
    async fn download(url: &str, dest: &Path) -> Result<()> {
        let resp = reqwest::get(url)
            .await
            .with_context(|| format!("下载第三方 mod 失败: {url}"))?;
        if !resp.status().is_success() {
            anyhow::bail!("下载第三方 mod 失败: HTTP {}", resp.status());
        }
        let bytes = resp.bytes().await.context("读取下载内容失败")?;
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(dest, &bytes)?;
        info!("第三方 mod 已下载到 {}", dest.display());
        Ok(())
    }
}
