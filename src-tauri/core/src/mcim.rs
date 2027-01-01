//! MCIM（Modrinth 镜像站）资源获取的 URL 构造与降级策略。
//!
//! 本模块只做**纯字符串/枚举逻辑**，不发起任何网络请求，可在任意平台单测。
//! 实际的 HTTP 请求由上层 `services::mcim` 负责，本模块保证「官方源优先、镜像兜底」的
//! URL 拼装规则与域名替换规则唯一且可验证。
//!
//! 依据（见仓库升级方案 §5.2）：
//! - Modrinth API：`api.modrinth.com` → 镜像 `mod.mcimirror.top/modrinth`
//! - Modrinth CDN：`cdn.modrinth.com` → 镜像 `mod.mcimirror.top`
//! - 100% 兼容官方 API 结构，可直接替换域名。

/// 官方 Modrinth API 根地址（含 `/v2`）。
pub const OFFICIAL_API: &str = "https://api.modrinth.com/v2";

/// MCIM 镜像 Modrinth API 根地址（含 `/modrinth/v2`）。
pub const MIRROR_API: &str = "https://mod.mcimirror.top/modrinth/v2";

/// 官方 Modrinth CDN 根地址。
pub const OFFICIAL_CDN: &str = "https://cdn.modrinth.com";

/// MCIM 镜像 CDN 根地址。
pub const MIRROR_CDN: &str = "https://mod.mcimirror.top";

/// 搜索接口的 `facets` 参数（过滤出「项目类型 = mod」），已做百分号编码。
const ENCODED_MOD_FACETS: &str = "%5B%5B%22project_type%3Amod%22%5D%5D";

/// 数据源：官方源或 MCIM 镜像源。
///
/// 请求一律「官方优先、镜像兜底」；[`Source::fallback`] 描述了这一降级顺序。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    /// 官方 Modrinth（无鉴权，默认首选）。
    Official,
    /// MCIM 镜像站（国内可达，官方失败时兜底）。
    Mirror,
}

impl Source {
    /// 当前源对应的 API 根地址。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::mcim::{Source, OFFICIAL_API, MIRROR_API};
    ///
    /// assert_eq!(Source::Official.api_base(), OFFICIAL_API);
    /// assert_eq!(Source::Mirror.api_base(), MIRROR_API);
    /// ```
    pub fn api_base(self) -> &'static str {
        match self {
            Self::Official => OFFICIAL_API,
            Self::Mirror => MIRROR_API,
        }
    }

    /// 降级后的下一数据源：官方 → 镜像；镜像已是最末级，保持镜像。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::mcim::Source;
    ///
    /// assert_eq!(Source::Official.fallback(), Source::Mirror);
    /// assert_eq!(Source::Mirror.fallback(), Source::Mirror);
    /// ```
    pub fn fallback(self) -> Source {
        match self {
            Self::Official => Self::Mirror,
            Self::Mirror => Self::Mirror,
        }
    }
}

/// 构造「项目详情」接口 URL：`GET /project/{slug|id}`。
///
/// # Examples
///
/// ```
/// use ibuprofen_core::mcim::{project_url, Source};
///
/// assert_eq!(
///     project_url(Source::Official, "sodium"),
///     "https://api.modrinth.com/v2/project/sodium"
/// );
/// ```
pub fn project_url(source: Source, slug: &str) -> String {
    format!("{}/project/{}", source.api_base(), slug)
}

/// 构造「项目版本列表」接口 URL：`GET /project/{slug|id}/version`。
///
/// # Examples
///
/// ```
/// use ibuprofen_core::mcim::{versions_url, Source};
///
/// assert_eq!(
///     versions_url(Source::Mirror, "sodium"),
///     "https://mod.mcimirror.top/modrinth/v2/project/sodium/version"
/// );
/// ```
pub fn versions_url(source: Source, slug: &str) -> String {
    format!("{}/project/{}/version", source.api_base(), slug)
}

/// 构造「搜索」接口 URL：`GET /search?query=...&facets=...&limit=...`。
///
/// 入参 `query` 为原始关键词，内部做百分号编码（空格编码为 `+`）。
///
/// # Examples
///
/// ```
/// use ibuprofen_core::mcim::{search_url, Source};
///
/// assert_eq!(
///     search_url(Source::Official, "sodium", 20),
///     "https://api.modrinth.com/v2/search?query=sodium&facets=%5B%5B%22project_type%3Amod%22%5D%5D&limit=20"
/// );
/// assert_eq!(
///     search_url(Source::Mirror, "矿物 生成", 10),
///     "https://mod.mcimirror.top/modrinth/v2/search?query=%E7%9F%BF%E7%89%A9+%E7%94%9F%E6%88%90&facets=%5B%5B%22project_type%3Amod%22%5D%5D&limit=10"
/// );
/// ```
pub fn search_url(source: Source, query: &str, limit: usize) -> String {
    format!(
        "{}/search?query={}&facets={}&limit={}",
        source.api_base(),
        percent_encode(query),
        ENCODED_MOD_FACETS,
        limit
    )
}

/// 把官方 Modrinth 的 API / CDN 地址替换为 MCIM 镜像地址。
///
/// - `https://api.modrinth.com/...` → `https://mod.mcimirror.top/modrinth/...`
/// - `https://cdn.modrinth.com/...` → `https://mod.mcimirror.top/...`
///
/// 非 Modrinth 官方地址返回 `None`（不做替换，交由上层按官方地址处理）。
///
/// # Examples
///
/// ```
/// use ibuprofen_core::mcim::to_mirror;
///
/// assert_eq!(
///     to_mirror("https://api.modrinth.com/v2/project/sodium"),
///     Some("https://mod.mcimirror.top/modrinth/v2/project/sodium".to_string())
/// );
/// assert_eq!(
///     to_mirror("https://cdn.modrinth.com/data/AABBCC/versions/1.0/x.jar"),
///     Some("https://mod.mcimirror.top/data/AABBCC/versions/1.0/x.jar".to_string())
/// );
/// assert_eq!(to_mirror("https://example.com/a.jar"), None);
/// ```
pub fn to_mirror(url: &str) -> Option<String> {
    if let Some(rest) = url.strip_prefix("https://api.modrinth.com") {
        return Some(format!("https://mod.mcimirror.top/modrinth{}", rest));
    }
    if let Some(rest) = url.strip_prefix("https://cdn.modrinth.com") {
        return Some(format!("https://mod.mcimirror.top{}", rest));
    }
    None
}

/// 对 URL 查询参数做百分号编码（保留非保留字符，空格编码为 `+`，其余按 UTF-8 字节编码）。
fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
