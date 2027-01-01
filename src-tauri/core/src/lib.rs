//! Ibuprofen Loader 核心业务逻辑库。
//!
//! 本 crate 只包含与 Tauri/平台无关的纯业务逻辑，可独立于桌面应用进行编译与测试。
//! 当前提供四个能力：
//!
//! - [`version`]：网易我的世界「游戏版本 → 模组加载器（Forge/NeoForge）→ 注入目录 →
//!   第三方 mod jar 命名」的兼容矩阵，以及模组兼容性校验。
//! - [`paths`]：网易我的世界目录结构解析，含 forge 与 neoforge 的双 `.minecraft` 路径、
//!   `cache\game` 覆盖目录等。
//! - [`content`]：注入内容类型（mods / config / resourcepacks）的统一目录名。
//! - [`mcim`]：MCIM（Modrinth 镜像站）资源获取的 URL 构造与降级策略。
//!
//! 数据依据见仓库维护者整理的兼容矩阵（Koud-Wind/Netease-minecraft-LAN-connects-to-Server）。

pub mod content;
pub mod error;
pub mod mcim;
pub mod paths;
pub mod version;

pub use content::ContentKind;
pub use error::CoreError;
pub use mcim::Source;
pub use paths::GamePaths;
pub use version::{GameVersion, ModLoader, VersionProfile};
