# Ibuprofen Loader v3

<div align="center">

<img src="banner.png" alt="Ibuprofen Loader" width="100%" />

[![Rust](https://img.shields.io/badge/Rust-1.77%2B-orange.svg)](https://www.rust-lang.org/)
[![Vue](https://img.shields.io/badge/Vue-3-green.svg)](https://vuejs.org/)
[![Tauri](https://img.shields.io/badge/Tauri-v2-blue.svg)](https://tauri.app/)

[![Github last commit](https://img.shields.io/github/last-commit/slfftz2011/Ibuprofen-Loader)](https://github.com/slfftz2011/Ibuprofen-Loader/commits/)
[![Github commit activity](https://img.shields.io/github/commit-activity/w/slfftz2011/Ibuprofen-Loader)](https://github.com/slfftz2011/Ibuprofen-Loader/activity/)
[![Github contributors](https://img.shields.io/github/contributors/slfftz2011/Ibuprofen-Loader)](https://github.com/slfftz2011/Ibuprofen-Loader/contributors/)

![Github code size](https://img.shields.io/github/languages/code-size/slfftz2011/Ibuprofen-Loader)
![GitHub repo size](https://img.shields.io/github/repo-size/slfftz2011/Ibuprofen-Loader)

[![GitHub Downloads](https://img.shields.io/github/downloads/slfftz2011/Ibuprofen-Loader/total)](https://github.com/slfftz2011/Ibuprofen-Loader/releases/)
[![GitHub Tag](https://img.shields.io/github/v/tag/slfftz2011/Ibuprofen-Loader?include_prereleases)](https://github.com/slfftz2011/Ibuprofen-Loader/releases/)
![GitHub Repo stars](https://img.shields.io/github/stars/slfftz2011/Ibuprofen-Loader)

</div>

## 现代化网易我的世界组件注入器

**Ibuprofen Loader** 是 C++ 版本 [Netease Mod Injector 2](https://github.com/slfftz2011/NeteaseModInjector2) 的重写，使用 **Rust + Vue 3 + TypeScript** 技术栈。

它利用网易启动器的 **cache 覆盖机制**，把组件（模组 / 配置 / 资源包）写入
`\MCLDownload\cache\game\V_1_??\`，进入对应版本时由启动器自动覆盖到游戏目录，
比直接复制文件夹更可靠；并支持替换网易官方强装 mod、从 Modrinth 镜像站下载模组。

### 📦 快速开始

1. **下载最新版本**（当前最新 `3.0.0-rc-4`）：

| 版本 | 适用系统 | 下载 |
|---|---|---|
| `3.0.0-rc-4` | Windows 10 / 11（依赖系统 WebView2） | [![download](https://img.shields.io/badge/download-3.0.0--rc--4-blue)](https://github.com/slfftz2011/Ibuprofen-Loader/releases/tag/3.0.0-rc-4) |
| `3.0.0-rc-4-win7` | Windows 7 / 8 / 8.1（内置 WebView2 运行时） | [![download](https://img.shields.io/badge/download-3.0.0--rc--4--win7-green)](https://github.com/slfftz2011/Ibuprofen-Loader/releases/tag/3.0.0-rc-4-win7) |

> 全部历史版本见 [Releases 页面](https://github.com/slfftz2011/Ibuprofen-Loader/releases)。

2. **准备组件**：组件库按「类型 / 版本目录」两层组织，版本目录名即网易 cache 目录名：

```
components/
├── mods/            # 模组
│   ├── V_1_20/          # 1.20.1（Forge）
│   └── V_1_21_11/       # 1.21.11（NeoForge）
├── config/          # 配置
│   └── V_1_21_11/
└── resourcepacks/   # 资源包
    └── V_1_21_11/
```

   也可以直接在应用内「模组下载」页搜索并下载模组，自动归入对应版本目录。

3. **运行**：
```
ibuprofen_loader.exe
```

### ✨ 核心功能

1. **自动检测网易 MC 路径**（注册表 `HKCU\Software\Netease\MCLauncher\DownloadPath`）
2. **组件多选注入**（勾选需要的「类型 + 版本」组件，目标版本手动选择）
3. **cache 覆盖注入**（写入 `cache\game\V_1_??\`，由启动器覆盖到游戏目录）
4. **Forge / NeoForge 双路径**（1.21.0 及以前走 `Game\.minecraft`，1.21.8 起走 `netease_minecraft_neoforge`）
5. **官方强装 mod 替换**（删除 `@0` 官方 mod，内置第三方网易 mod 自动替换，下载回退）
6. **模组资源下载**（Modrinth 搜索 / 版本 / 下载，官方源失败自动降级 MCIM 镜像）
7. **网络状态检查**

### 🗺️ 版本与加载器兼容矩阵

| 网易版本 | cache 目录 | loader | 注入目录 |
|---|---|---|---|
| 1.12.2 | `V_1_12_2` | Forge | `Game\.minecraft` |
| 1.20.1 | `V_1_20` | Forge | `Game\.minecraft` |
| 1.21.0 | `V_1_21` | Forge | `Game\.minecraft` |
| 1.21.8 | `V_1_21_8` | NeoForge | `netease_minecraft_neoforge` |
| 1.21.10 | `V_1_21_10` | NeoForge | `netease_minecraft_neoforge` |
| 1.21.11 | `V_1_21_11` | NeoForge | `netease_minecraft_neoforge` |

### 🛠️ 开发环境

```bash
# 克隆项目
git clone "https://github.com/slfftz2011/Ibuprofen-Loader"

# 安装依赖
npm install

# 开发模式
npm run tauri dev

# 生产构建
npm run tauri build
```

### 📁 项目结构

```
Ibuprofen Loader/
├── src/                      # Vue 前端
│   ├── views/               # 页面（首页 / 组件管理 / 模组下载 / 注入 / 设置 / 关于）
│   ├── components/          # 公共组件
│   ├── stores/              # Pinia 状态
│   ├── api/                 # Tauri IPC 客户端
│   └── types/               # 共享类型定义
├── src-tauri/               # Rust 后端
│   ├── core/                # 核心业务库（版本矩阵 / 路径解析 / MCIM URL，零 Tauri 依赖可独立测试）
│   ├── src/
│   │   ├── commands/        # Tauri 命令（薄适配层）
│   │   └── services/        # 业务实现（注入 / 组件扫描 / MCIM 客户端等）
│   ├── resources/           # 内置第三方网易 mod jar
│   └── icons/               # 应用图标（草方块 + 扳手）
└── README.md                # 本文档
```

### 🛠️ 构建配置

| 分支 | 说明 | Rust | 依赖 |
|---|---|---|---|
| `loader` | 主线（Windows 10+） | stable（1.80+） | 系统 WebView2 |
| `win7` | Windows 7 兼容版 | 1.77.2（MSRV） | 内置 WebView2 109 运行时 |

- **Node**: 20+
- **Tauri**: v2.10+
- **Vue**: 3.5+

### 📄 许可证

[MIT License](LICENSE)

### 🤝 鸣谢

- **闪烁的红石君** - 原始技术支持
- **[Koud-Wind/Netease-minecraft-LAN-connects-to-Server](https://github.com/Koud-Wind/Netease-minecraft-LAN-connects-to-Server)** - 版本兼容矩阵与官方 mod 替换方案
- **[MCIM 镜像站](https://docs.mcimirror.top)** - Modrinth 国内镜像
- **Tauri 团队** - 跨平台框架
- **Rust/Vue 社区** - 优秀生态

### 📞 联系

```
作者: SLFFTZ520
邮箱: slfftz520@163.com
GitHub: https://github.com/slfftz2011
```

---
*Ibuprofen Loader - 布洛芬，给你的网易降降温！*
