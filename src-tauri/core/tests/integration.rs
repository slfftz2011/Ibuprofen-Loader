//! `ibuprofen-core` 集成测试：验证版本/加载器兼容矩阵与路径解析的公共 API。

use ibuprofen_core::{ContentKind, GamePaths, GameVersion, ModLoader, VersionProfile};

#[test]
fn parses_all_game_versions() {
    let cases = [
        ("1.12.2", GameVersion::V1_12_2),
        ("1.20.1", GameVersion::V1_20_1),
        ("1.21.0", GameVersion::V1_21_0),
        ("1.21.8", GameVersion::V1_21_8),
        ("1.21.10", GameVersion::V1_21_10),
        ("1.21.11", GameVersion::V1_21_11),
    ];
    for (s, expected) in cases {
        assert_eq!(GameVersion::parse(s), Ok(expected), "failed to parse {s}");
    }
}

#[test]
fn rejects_unknown_game_version() {
    assert!(GameVersion::parse("1.21.9").is_err());
    assert!(GameVersion::parse("").is_err());
    assert!(GameVersion::parse("1.7.10").is_err());
}

#[test]
fn parses_trimmed_version() {
    assert_eq!(GameVersion::parse("  1.21.11  "), Ok(GameVersion::V1_21_11));
}

#[test]
fn parses_mod_loaders() {
    assert_eq!(ModLoader::parse("forge"), Ok(ModLoader::Forge));
    assert_eq!(ModLoader::parse("Forge"), Ok(ModLoader::Forge));
    assert_eq!(ModLoader::parse("neoforge"), Ok(ModLoader::NeoForge));
    assert_eq!(ModLoader::parse("NeoForge"), Ok(ModLoader::NeoForge));
    assert_eq!(ModLoader::parse("neo_forge"), Ok(ModLoader::NeoForge));
}

#[test]
fn rejects_unknown_loader() {
    assert!(ModLoader::parse("fabric").is_err());
    assert!(ModLoader::parse("quilt").is_err());
}

#[test]
fn maps_profiles_correctly() {
    let expected = [
        (
            GameVersion::V1_12_2,
            ModLoader::Forge,
            "V_1_12_2",
            "1122@3@16.jar",
            None,
        ),
        (
            GameVersion::V1_20_1,
            ModLoader::Forge,
            "V_1_20",
            "1201@3@16.jar",
            None,
        ),
        (
            GameVersion::V1_21_0,
            ModLoader::Forge,
            "V_1_21",
            "1210@3@16.jar",
            None,
        ),
        (
            GameVersion::V1_21_8,
            ModLoader::NeoForge,
            "V_1_21_8",
            "1218@3@16.jar",
            Some("9.0.18"),
        ),
        (
            GameVersion::V1_21_10,
            ModLoader::NeoForge,
            "V_1_21_10",
            "12110@3@16.jar",
            Some("10.0.32"),
        ),
        (
            GameVersion::V1_21_11,
            ModLoader::NeoForge,
            "V_1_21_11",
            "12111@3@16.jar",
            Some("10.0.36"),
        ),
    ];

    for (version, loader, cache_dir, mod_jar, loader_version) in expected {
        let profile = VersionProfile::of(version);
        assert_eq!(profile.version, version);
        assert_eq!(profile.loader, loader, "{version} should use {loader}");
        assert_eq!(
            profile.cache_dir, cache_dir,
            "wrong cache dir for {version}"
        );
        assert_eq!(profile.mod_jar, mod_jar, "wrong mod jar for {version}");
        assert_eq!(
            profile.loader_version, loader_version,
            "wrong loader version for {version}"
        );
    }
}

#[test]
fn neoforge_boundary_is_1_21_8() {
    // 1.21.0 及以前为 Forge，1.21.8 起为 NeoForge。
    for forge_version in [
        GameVersion::V1_12_2,
        GameVersion::V1_20_1,
        GameVersion::V1_21_0,
    ] {
        assert!(
            !forge_version.uses_neoforge(),
            "{forge_version} should be Forge"
        );
    }
    for neo_version in [
        GameVersion::V1_21_8,
        GameVersion::V1_21_10,
        GameVersion::V1_21_11,
    ] {
        assert!(
            neo_version.uses_neoforge(),
            "{neo_version} should be NeoForge"
        );
    }
}

#[test]
fn supports_loader_matches_profile() {
    assert!(VersionProfile::of(GameVersion::V1_21_11).supports_loader(ModLoader::NeoForge));
    assert!(!VersionProfile::of(GameVersion::V1_21_11).supports_loader(ModLoader::Forge));
    assert!(VersionProfile::of(GameVersion::V1_20_1).supports_loader(ModLoader::Forge));
    assert!(!VersionProfile::of(GameVersion::V1_20_1).supports_loader(ModLoader::NeoForge));
}

#[test]
fn check_compat_accepts_matching_mod() {
    let profile = VersionProfile::of(GameVersion::V1_21_11);
    assert!(profile
        .check_compat(ModLoader::NeoForge, GameVersion::V1_21_11)
        .is_ok());
}

#[test]
fn check_compat_rejects_wrong_loader() {
    let profile = VersionProfile::of(GameVersion::V1_21_11);
    let err = profile
        .check_compat(ModLoader::Forge, GameVersion::V1_21_11)
        .unwrap_err();
    assert!(
        err.to_string().contains("加载器"),
        "unexpected error: {err}"
    );
}

#[test]
fn check_compat_rejects_wrong_game_version() {
    let profile = VersionProfile::of(GameVersion::V1_21_11);
    let err = profile
        .check_compat(ModLoader::NeoForge, GameVersion::V1_21_8)
        .unwrap_err();
    assert!(
        err.to_string().contains("游戏版本"),
        "unexpected error: {err}"
    );
}

#[test]
fn detects_official_mod_by_at0_suffix() {
    let profile = VersionProfile::of(GameVersion::V1_21_11);
    assert!(profile.is_official_mod("4620273834210283309@3@0.jar"));
    assert!(profile.is_official_mod("anything@0"));
    assert!(!profile.is_official_mod("12111@3@16.jar"));
    assert!(!profile.is_official_mod("sodium.jar"));
}

#[test]
fn lists_all_versions_in_order() {
    let all = GameVersion::all();
    assert_eq!(all.len(), 6);
    assert_eq!(all[0], GameVersion::V1_12_2);
    assert_eq!(all[5], GameVersion::V1_21_11);
    assert_eq!(GameVersion::latest(), GameVersion::V1_21_11);
}

#[test]
fn resolves_forge_paths() {
    let root = std::path::PathBuf::from("MCLDownload");
    let paths = GamePaths::new(&root);
    assert_eq!(
        paths.forge_minecraft_dir(),
        root.join("Game").join(".minecraft")
    );
    assert_eq!(
        paths.mods_dir(ModLoader::Forge),
        root.join("Game").join(".minecraft").join("mods")
    );
}

#[test]
fn resolves_neoforge_paths() {
    // 用带父目录的路径模拟真实场景：netease_minecraft_neoforge 位于 MCLDownload 的父目录下，
    // 且该目录本身即实例根目录（无 .minecraft 子层）。
    let root = std::path::PathBuf::from("games").join("MCLDownload");
    let paths = GamePaths::new(&root);
    let neoforge_dir = std::path::PathBuf::from("games").join("netease_minecraft_neoforge");
    assert_eq!(paths.neoforge_minecraft_dir(), neoforge_dir);
    assert_eq!(
        paths.mods_dir(ModLoader::NeoForge),
        neoforge_dir.join("mods")
    );
}

#[test]
fn resolves_cache_override_dirs() {
    let root = std::path::PathBuf::from("MCLDownload");
    let paths = GamePaths::new(&root);
    let profile = VersionProfile::of(GameVersion::V1_21_11);
    assert_eq!(
        paths.cache_override_dir(&profile),
        root.join("cache").join("game").join("V_1_21_11")
    );
    assert_eq!(
        paths.cache_override_mods_dir(&profile),
        root.join("cache")
            .join("game")
            .join("V_1_21_11")
            .join("mods")
    );
}

#[test]
fn profile_is_stable_across_recomputes() {
    for version in GameVersion::all() {
        assert_eq!(version.profile(), VersionProfile::of(*version));
        assert_eq!(version.loader(), version.profile().loader);
    }
}

#[test]
fn resolves_profile_from_cache_dir() {
    assert_eq!(
        VersionProfile::from_cache_dir("V_1_21_11").unwrap(),
        VersionProfile::of(GameVersion::V1_21_11)
    );
    assert_eq!(
        VersionProfile::from_cache_dir("V_1_20").unwrap(),
        VersionProfile::of(GameVersion::V1_20_1)
    );
    assert_eq!(
        VersionProfile::from_cache_dir("  V_1_12_2  ").unwrap(),
        VersionProfile::of(GameVersion::V1_12_2)
    );
    assert!(VersionProfile::from_cache_dir("V_1_99").is_err());
    assert!(VersionProfile::from_cache_dir("").is_err());
}

#[test]
fn every_version_dir_roundtrips() {
    for version in GameVersion::all() {
        let profile = VersionProfile::of(*version);
        let back = VersionProfile::from_cache_dir(profile.cache_dir).unwrap();
        assert_eq!(back, profile, "cache dir {} should roundtrip", profile.cache_dir);
    }
}

#[test]
fn parses_content_kinds() {
    assert_eq!(ContentKind::parse("mods"), Some(ContentKind::Mods));
    assert_eq!(ContentKind::parse("Config"), Some(ContentKind::Config));
    assert_eq!(ContentKind::parse("configs"), Some(ContentKind::Config));
    assert_eq!(ContentKind::parse("resourcepacks"), Some(ContentKind::Resourcepacks));
    assert_eq!(ContentKind::parse("other"), None);
}

#[test]
fn content_kind_dir_names_match_game_layout() {
    assert_eq!(ContentKind::Mods.dir_name(), "mods");
    assert_eq!(ContentKind::Config.dir_name(), "config");
    assert_eq!(ContentKind::Resourcepacks.dir_name(), "resourcepacks");
    assert_eq!(ContentKind::all().len(), 3);
}

#[test]
fn resolves_cache_kind_dirs() {
    let root = std::path::PathBuf::from("MCLDownload");
    let paths = GamePaths::new(&root);
    let profile = VersionProfile::of(GameVersion::V1_21_11);
    let base = root.join("cache").join("game").join("V_1_21_11");
    assert_eq!(
        paths.cache_override_kind_dir(&profile, ContentKind::Mods),
        base.join("mods")
    );
    assert_eq!(
        paths.cache_override_kind_dir(&profile, ContentKind::Config),
        base.join("config")
    );
    assert_eq!(
        paths.cache_override_kind_dir(&profile, ContentKind::Resourcepacks),
        base.join("resourcepacks")
    );
}
