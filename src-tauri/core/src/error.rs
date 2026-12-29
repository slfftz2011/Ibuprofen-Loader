//! 核心库的结构化错误类型。

use thiserror::Error;

/// 核心业务逻辑可能产生的错误。
///
/// 使用 `thiserror` 派生，确保错误信息稳定、可读且可被上层映射为 IPC 错误码。
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    /// 无法识别的游戏版本字符串。
    #[error("无法识别的游戏版本: {0}")]
    UnknownGameVersion(String),

    /// 无法识别的模组加载器字符串。
    #[error("无法识别的模组加载器: {0}")]
    UnknownModLoader(String),

    /// 无法识别的 cache 覆盖目录名。
    #[error("无法识别的 cache 覆盖目录: {0}")]
    UnknownCacheDir(String),

    /// 模组声明的加载器/版本与目标不兼容。
    #[error("模组与目标版本或加载器不兼容: {0}")]
    IncompatibleMod(String),
}
