//! MCIM（Modrinth 镜像站）HTTP 客户端。
//!
//! 负责发起实际的搜索 / 版本列表 / 下载请求，并实现「官方源优先、镜像兜底」的降级策略。
//! URL 拼装规则由 `ibuprofen_core::mcim` 提供（纯逻辑、可单测），本模块只做网络 I/O 与
//! 响应解析。

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::fs;
use tokio::io::AsyncWriteExt;
use tracing::{info, warn};

use ibuprofen_core::mcim::{search_url, to_mirror, versions_url, Source};

const USER_AGENT: &str = concat!(
    "IbuprofenLoader/",
    env!("CARGO_PKG_VERSION"),
    " (github.com/slfftz2011/Ibuprofen-Loader)"
);

/// 搜索命中的单个项目。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct SearchHit {
    pub slug: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
}

/// 搜索接口响应。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct SearchResponse {
    pub hits: Vec<SearchHit>,
    #[serde(default)]
    pub total_hits: u64,
}

/// 版本的文件条目。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct McimFile {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub primary: bool,
}

/// 项目的单个版本。
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct McimVersion {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version_number: String,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub files: Vec<McimFile>,
    #[serde(default)]
    pub date_published: String,
    #[serde(default)]
    pub version_type: String,
}

/// MCIM / Modrinth 客户端。
pub struct McimClient {
    client: Client,
}

impl McimClient {
    /// 构建客户端（请求超时 30s，下载独立控制）。
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent(USER_AGENT)
            .build()
            .context("构建 HTTP 客户端失败")?;
        Ok(Self { client })
    }

    /// 按「官方 → 镜像」顺序请求 JSON 接口，官方失败自动降级镜像。
    async fn get_with_fallback<T, F>(&self, build_url: F) -> Result<T>
    where
        T: for<'de> Deserialize<'de>,
        F: Fn(Source) -> String,
    {
        let mut source = Source::Official;

        loop {
            let url = build_url(source);
            match self.get_json::<T>(&url).await {
                Ok(value) => return Ok(value),
                Err(err) => {
                    warn!("{} 源请求失败: {}（{url}）", source_label(source), err);
                    let next = source.fallback();
                    if next == source {
                        return Err(err);
                    }
                    source = next;
                }
            }
        }
    }

    /// 发起 GET 并解析 JSON。
    async fn get_json<T>(&self, url: &str) -> Result<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        let resp = self
            .client
            .get(url)
            .send()
            .await
            .with_context(|| format!("请求失败: {url}"))?
            .error_for_status()
            .with_context(|| format!("请求返回错误状态: {url}"))?;
        resp.json::<T>()
            .await
            .with_context(|| format!("解析响应失败: {url}"))
    }

    /// 搜索模组。
    pub async fn search(&self, query: &str, limit: usize) -> Result<SearchResponse> {
        self.get_with_fallback(|s| search_url(s, query, limit))
            .await
    }

    /// 获取项目版本列表。
    pub async fn versions(&self, slug: &str) -> Result<Vec<McimVersion>> {
        self.get_with_fallback(|s| versions_url(s, slug)).await
    }

    /// 下载文件到目标目录，返回落地后的绝对路径。
    ///
    /// 文件 URL 为 Modrinth CDN 地址时，官方下载失败会自动切换到镜像 CDN 重试。
    /// `filename` 由调用方提供（来自版本信息的 `files[].filename`），避免从 URL 推断。
    pub async fn download(
        &self,
        url: &str,
        filename: &str,
        dest_dir: &Path,
    ) -> Result<PathBuf> {
        fs::create_dir_all(dest_dir)
            .await
            .with_context(|| format!("创建下载目录失败: {}", dest_dir.display()))?;

        match self.download_once(url, filename, dest_dir).await {
            Ok(path) => {
                info!("下载完成: {}", path.display());
                Ok(path)
            }
            Err(err) => {
                warn!("官方源下载失败: {err}");
                match to_mirror(url) {
                    Some(mirror) => {
                        let path = self.download_once(&mirror, filename, dest_dir).await?;
                        info!("镜像下载完成: {}", path.display());
                        Ok(path)
                    }
                    None => Err(err),
                }
            }
        }
    }

    /// 单次下载（流式写盘，避免大文件占用内存）。
    async fn download_once(
        &self,
        url: &str,
        filename: &str,
        dest_dir: &Path,
    ) -> Result<PathBuf> {
        let resp = self
            .client
            .get(url)
            .send()
            .await
            .with_context(|| format!("下载请求失败: {url}"))?
            .error_for_status()
            .with_context(|| format!("下载返回错误状态: {url}"))?;

        let dest = dest_dir.join(filename);
        let mut file = fs::File::create(&dest)
            .await
            .with_context(|| format!("创建文件失败: {}", dest.display()))?;

        let mut resp = resp;
        while let Some(chunk) = resp
            .chunk()
            .await
            .with_context(|| format!("读取响应流失败: {url}"))?
        {
            file.write_all(&chunk)
                .await
                .with_context(|| format!("写入文件失败: {}", dest.display()))?;
        }
        file.flush().await.ok();

        Ok(dest)
    }
}

fn source_label(source: Source) -> &'static str {
    match source {
        Source::Official => "官方",
        Source::Mirror => "镜像",
    }
}
