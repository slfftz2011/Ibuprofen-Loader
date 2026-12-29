//! 注入内容类型（mods / config / resourcepacks）。
//!
//! 组件库与游戏目录统一使用本枚举的 [`ContentKind::dir_name`] 作为目录名，避免
//! `config` / `configs` 之类的大小写、单复数歧义：组件库目录、游戏目录、cache 覆盖
//! 目录三处完全同名，注入时零映射。

/// 可注入的内容类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentKind {
    /// 模组（`mods`）。
    Mods,
    /// 配置（`config`）。
    Config,
    /// 资源包（`resourcepacks`）。
    Resourcepacks,
}

impl ContentKind {
    /// 目录名（组件库、游戏目录、cache 覆盖目录三处同名）。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::ContentKind;
    ///
    /// assert_eq!(ContentKind::Mods.dir_name(), "mods");
    /// assert_eq!(ContentKind::Config.dir_name(), "config");
    /// assert_eq!(ContentKind::Resourcepacks.dir_name(), "resourcepacks");
    /// ```
    pub fn dir_name(self) -> &'static str {
        match self {
            Self::Mods => "mods",
            Self::Config => "config",
            Self::Resourcepacks => "resourcepacks",
        }
    }

    /// 从目录名解析，大小写不敏感，兼容常见的单复数写法。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::ContentKind;
    ///
    /// assert_eq!(ContentKind::parse("mods"), Some(ContentKind::Mods));
    /// assert_eq!(ContentKind::parse("Config"), Some(ContentKind::Config));
    /// assert_eq!(ContentKind::parse("configs"), Some(ContentKind::Config));
    /// assert_eq!(ContentKind::parse("other"), None);
    /// ```
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "mods" | "mod" => Some(Self::Mods),
            "config" | "configs" => Some(Self::Config),
            "resourcepacks" | "resourcepack" | "resource_packs" => Some(Self::Resourcepacks),
            _ => None,
        }
    }

    /// 全部内容类型（固定顺序，用于遍历扫描与 UI 分组）。
    pub fn all() -> &'static [Self] {
        &[Self::Mods, Self::Config, Self::Resourcepacks]
    }

    /// 中文展示名。
    pub fn label(self) -> &'static str {
        match self {
            Self::Mods => "模组",
            Self::Config => "配置",
            Self::Resourcepacks => "资源包",
        }
    }
}

impl std::fmt::Display for ContentKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.dir_name())
    }
}
