//! 网易我的世界「版本 → 加载器 → 注入目录 → mod 命名」兼容矩阵。
//!
//! 关键结论：
//!
//! - 1.21.0 及以前使用 **Forge**，1.21.8 起使用 **NeoForge**。
//! - 每个版本对应唯一的 `cache` 覆盖目录（如 `V_1_21_11`）与第三方 mod jar 名
//!   （如 `12111@3@16.jar`）。
//! - 网易官方强装 mod 的文件名特征为 `*@0.*`（`@0` 结尾），注入时应删除。

use crate::error::CoreError;

/// 网易我的世界支持的 Java 版游戏版本。
///
/// 变体顺序即版本递增顺序，勿打乱。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameVersion {
    /// 1.12.2
    V1_12_2,
    /// 1.20.1
    V1_20_1,
    /// 1.21.0
    V1_21_0,
    /// 1.21.8
    V1_21_8,
    /// 1.21.10
    V1_21_10,
    /// 1.21.11
    V1_21_11,
}

impl GameVersion {
    /// 解析版本字符串（如 `"1.21.11"`），忽略首尾空白。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::{GameVersion, ModLoader};
    ///
    /// let v = GameVersion::parse("1.21.11").unwrap();
    /// assert_eq!(v, GameVersion::V1_21_11);
    /// assert_eq!(v.loader(), ModLoader::NeoForge);
    /// ```
    pub fn parse(s: &str) -> Result<Self, CoreError> {
        match s.trim() {
            "1.12.2" => Ok(Self::V1_12_2),
            "1.20.1" => Ok(Self::V1_20_1),
            "1.21.0" => Ok(Self::V1_21_0),
            "1.21.8" => Ok(Self::V1_21_8),
            "1.21.10" => Ok(Self::V1_21_10),
            "1.21.11" => Ok(Self::V1_21_11),
            other => Err(CoreError::UnknownGameVersion(other.to_string())),
        }
    }

    /// 版本号字符串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V1_12_2 => "1.12.2",
            Self::V1_20_1 => "1.20.1",
            Self::V1_21_0 => "1.21.0",
            Self::V1_21_8 => "1.21.8",
            Self::V1_21_10 => "1.21.10",
            Self::V1_21_11 => "1.21.11",
        }
    }

    /// 返回该版本的完整档案。
    pub fn profile(self) -> VersionProfile {
        VersionProfile::of(self)
    }

    /// 该版本使用的模组加载器。
    pub fn loader(self) -> ModLoader {
        self.profile().loader
    }

    /// 是否使用 NeoForge（1.21.8 起为 `true`）。
    pub fn uses_neoforge(self) -> bool {
        self.loader() == ModLoader::NeoForge
    }

    /// 全部支持的版本（按版本递增顺序）。
    pub fn all() -> &'static [Self] {
        &[
            Self::V1_12_2,
            Self::V1_20_1,
            Self::V1_21_0,
            Self::V1_21_8,
            Self::V1_21_10,
            Self::V1_21_11,
        ]
    }

    /// 最新支持的版本（当前为 1.21.11）。
    pub fn latest() -> Self {
        Self::V1_21_11
    }
}

impl std::fmt::Display for GameVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 模组加载器类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModLoader {
    /// Forge（1.21.0 及以前）。
    Forge,
    /// NeoForge（1.21.8 起）。
    NeoForge,
}

impl ModLoader {
    /// 解析加载器字符串，大小写不敏感，`neoforge` 与 `neo_forge` 等价。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::ModLoader;
    ///
    /// assert_eq!(ModLoader::parse("NeoForge").unwrap(), ModLoader::NeoForge);
    /// assert_eq!(ModLoader::parse("forge").unwrap(), ModLoader::Forge);
    /// assert!(ModLoader::parse("fabric").is_err());
    /// ```
    pub fn parse(s: &str) -> Result<Self, CoreError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "forge" => Ok(Self::Forge),
            "neoforge" | "neo_forge" => Ok(Self::NeoForge),
            other => Err(CoreError::UnknownModLoader(other.to_string())),
        }
    }

    /// 加载器规范名称。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Forge => "forge",
            Self::NeoForge => "neoforge",
        }
    }
}

impl std::fmt::Display for ModLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 单个游戏版本的完整档案。
///
/// 把「网易版本 → 加载器 → cache 覆盖目录 → 第三方 mod jar → loader 版本」绑定为一个
/// 只读单元，避免各调用方自行散落映射常量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionProfile {
    /// 游戏版本。
    pub version: GameVersion,
    /// 该版本使用的模组加载器。
    pub loader: ModLoader,
    /// `cache\game` 下的覆盖目录名（如 `"V_1_21_11"`）。
    pub cache_dir: &'static str,
    /// 第三方 mod jar 名（如 `"12111@3@16.jar"`）。
    pub mod_jar: &'static str,
    /// NeoForge 的 loader 版本；Forge 版本为 [`None`]。
    pub loader_version: Option<&'static str>,
}

impl VersionProfile {
    /// 返回某版本的档案。
    pub fn of(version: GameVersion) -> Self {
        use GameVersion::*;
        match version {
            V1_12_2 => Self {
                version,
                loader: ModLoader::Forge,
                cache_dir: "V_1_12_2",
                mod_jar: "1122@3@16.jar",
                loader_version: None,
            },
            V1_20_1 => Self {
                version,
                loader: ModLoader::Forge,
                cache_dir: "V_1_20",
                mod_jar: "1201@3@16.jar",
                loader_version: None,
            },
            V1_21_0 => Self {
                version,
                loader: ModLoader::Forge,
                cache_dir: "V_1_21",
                mod_jar: "1210@3@16.jar",
                loader_version: None,
            },
            V1_21_8 => Self {
                version,
                loader: ModLoader::NeoForge,
                cache_dir: "V_1_21_8",
                mod_jar: "1218@3@16.jar",
                loader_version: Some("9.0.18"),
            },
            V1_21_10 => Self {
                version,
                loader: ModLoader::NeoForge,
                cache_dir: "V_1_21_10",
                mod_jar: "12110@3@16.jar",
                loader_version: Some("10.0.32"),
            },
            V1_21_11 => Self {
                version,
                loader: ModLoader::NeoForge,
                cache_dir: "V_1_21_11",
                mod_jar: "12111@3@16.jar",
                loader_version: Some("10.0.36"),
            },
        }
    }

    /// 由 cache 覆盖目录名（如 `"V_1_21_11"`）反查档案。
    ///
    /// 组件库按「类型 / 版本目录」两层组织，版本目录名即网易 cache 目录名（`V_1_??`），
    /// 本方法把目录名映射回唯一的 [`VersionProfile`]（版本 + 加载器）。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::{GameVersion, ModLoader, VersionProfile};
    ///
    /// let p = VersionProfile::from_cache_dir("V_1_21_11").unwrap();
    /// assert_eq!(p.version, GameVersion::V1_21_11);
    /// assert_eq!(p.loader, ModLoader::NeoForge);
    /// assert!(VersionProfile::from_cache_dir("V_1_99").is_err());
    /// ```
    pub fn from_cache_dir(cache_dir: &str) -> Result<Self, CoreError> {
        let cache_dir = cache_dir.trim();
        for version in GameVersion::all() {
            let profile = Self::of(*version);
            if profile.cache_dir == cache_dir {
                return Ok(profile);
            }
        }
        Err(CoreError::UnknownCacheDir(cache_dir.to_string()))
    }

    /// 判断某加载器是否与该版本兼容。
    pub fn supports_loader(self, loader: ModLoader) -> bool {
        self.loader == loader
    }

    /// 校验 Mod 声明的加载器与游戏版本是否匹配，不匹配返回错误。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::{GameVersion, ModLoader};
    ///
    /// let profile = GameVersion::V1_21_11.profile();
    /// assert!(profile.check_compat(ModLoader::NeoForge, GameVersion::V1_21_11).is_ok());
    /// assert!(profile.check_compat(ModLoader::Forge, GameVersion::V1_21_11).is_err());
    /// ```
    pub fn check_compat(
        self,
        loader: ModLoader,
        game_version: GameVersion,
    ) -> Result<(), CoreError> {
        if self.loader != loader {
            return Err(CoreError::IncompatibleMod(format!(
                "需要加载器 {}，声明为 {}",
                self.loader.as_str(),
                loader.as_str()
            )));
        }
        if self.version != game_version {
            return Err(CoreError::IncompatibleMod(format!(
                "需要游戏版本 {}，声明为 {}",
                self.version.as_str(),
                game_version.as_str()
            )));
        }
        Ok(())
    }

    /// 判断某文件名是否为网易官方强装 mod（`@0` 结尾，不含扩展名）。
    ///
    /// 网易官方 mod 的命名特征形如 `4620273834210283309@3@0.jar`，`@0` 标识其来源为
    /// 官方强装。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::VersionProfile;
    /// use ibuprofen_core::GameVersion;
    ///
    /// let profile = GameVersion::V1_21_11.profile();
    /// assert!(profile.is_official_mod("4620273834210283309@3@0.jar"));
    /// assert!(!profile.is_official_mod("12111@3@16.jar"));
    /// ```
    pub fn is_official_mod(self, file_name: &str) -> bool {
        let stem = file_name.strip_suffix(".jar").unwrap_or(file_name);
        stem.rsplit_once('@').is_some_and(|(_, tag)| tag == "0")
    }

    /// 该版本第三方网易 mod 的下载地址（Koud-Wind 仓库 raw 分支）。
    ///
    /// 仓库按版本建子目录 `{version}/jar/{mod_jar}`，jar 名中的 `@` 需编码为 `%40`。
    ///
    /// # Examples
    ///
    /// ```
    /// use ibuprofen_core::GameVersion;
    ///
    /// let url = GameVersion::V1_21_11.profile().netease_mod_url();
    /// assert!(url.ends_with("/1.21.11/jar/12111%403%4016.jar"));
    /// ```
    pub fn netease_mod_url(self) -> String {
        let version_dir = self.version.as_str();
        let jar = self.mod_jar.replace('@', "%40");
        format!(
            "https://raw.githubusercontent.com/Koud-Wind/Netease-minecraft-LAN-connects-to-Server/main/{version_dir}/jar/{jar}"
        )
    }
}
