# Windows 7 兼容分支说明（win7）

本分支（`win7`）的目标：让 Ibuprofen Loader 运行在 **Windows 7 SP1（x64）** 上。

## 一、核心结论

1. **Tauri 本身支持 Win7**：`tauri 2.10.2` 是最后一个 MSRV 为 `1.77.2` 的版本（`2.12` 起官方放弃 Win7，MSRV 提到 1.90）。
2. **真正的问题不在 Tauri 版本，而在依赖冻结**：2026 年的 `cargo update` 会把大量传递依赖拉到 `edition2024` / MSRV `1.82~1.94` 的新版本，而这些版本 **cargo 1.77.2 连 manifest 都解析不了**（`feature edition2024 is required`）。
3. **因此，正确做法是"冻结一份 MSRV ≤ 1.77、edition2021 的完整 Cargo.lock"**，而不是降 Tauri 版本。

## 二、三个硬约束（缺一不可）

| 约束 | 值 | 原因 |
|---|---|---|
| WebView2 | **109**（fixed runtime 随包分发） | Win7 装不了 ≥110；109 是最后支持 Win7 的版本 |
| Rust 工具链 | **1.77.2** | 最后一个内置 Win7 支持的 Rust 版本（已写入 `rust-toolchain.toml`） |
| 依赖 lock | 全部 **MSRV ≤ 1.77、edition2021** | 见上 |

## 三、本分支已完成的工作

### 1. `src-tauri/rust-toolchain.toml`
锁定 `channel = "1.77.2"`，target `x86_64-pc-windows-msvc`。

### 2. `src-tauri/tauri.conf.json`
`bundle.windows.webviewInstallMode` 设为 `fixedRuntime`，指向 `./WebView2`。

> 需手动把 WebView2 109 运行时解压到 `src-tauri/WebView2/`：
> - 下载：<https://github.com/westinyang/WebView2RuntimeArchive/releases/tag/109.0.1518.78>
> - 取 `Microsoft.WebView2.FixedVersionRuntime.109.0.1518.78.x64.cab`，解压到 `src-tauri/WebView2/`

### 3. `src-tauri/Cargo.toml`（关键 pin，均为 MSRV ≤ 1.77）

| 依赖 | 版本 | MSRV | 说明 |
|---|---|---|---|
| `tauri` | `=2.10.2` | 1.77.2 | 最后支持 Win7 的 Tauri 版本 |
| `tauri-build` | `=2.6.3` | 1.77.2 | 2.7.0 起 MSRV 提到 1.90 |
| `tauri-plugin-opener` | `=2.5.2` | — | 参考社区模板 |
| `tauri-plugin-dialog` | `=2.6.0` | 1.77.2 | |
| `tauri-plugin-fs` | `=2.5.0` | 1.77.2 | |
| `tauri-plugin-shell` | `=2.3.0` | 1.77.2 | 2.5.0 起 MSRV 1.90 |
| `tokio` | `=1.48.0` | 1.71 | |
| `uuid` | `=1.19.0` | 1.63 | |
| `rust-version` | `1.77` | — | 声明项目 MSRV |

`Cargo.lock` 内已进一步锁定 Tauri 子 crate：`tauri-runtime 2.10.1`、`tauri-runtime-wry 2.10.1`、`tauri-utils 2.9.3`、`tauri-macros 2.6.0`、`tauri-codegen 2.6.0`、`tauri-plugin 2.6.3`。

### 4. 前端 `package.json`
`@tauri-apps/api` / `@tauri-apps/cli` 对齐 `~2.10.2`，插件对齐后端版本。

## 四、仍未完成（需 Windows 环境收尾）

`Cargo.lock` 中仍有约 **49 个深度传递依赖** MSRV > 1.77（`time 0.3.55`、`icu_* 2.4`、`quick-xml 0.42`、`toml 1.2`、`indexmap 2.15`、`windows-registry 0.6` 等），其中部分已使用 **edition2024**，cargo 1.77.2 无法解析。这些依赖需按社区模板的版本整体冻结。

**权威参考**：<https://github.com/xialeistudio/tauri-template>（专为 Win7 设计，其 `src-tauri/Cargo.lock` 冻结了完整兼容版本，含 `wry 0.53.5`、`webview2-com 0.38.0`、`tao 0.34.5`、`darling 0.21.3`、`time 0.3.41`、`icu_* 1.5`、`serde_with 3.16.1` 等）。

### 推荐收尾步骤（在 Windows 10/11 环境）

```powershell
# 1. 安装 Rust 1.77.2（rust-toolchain.toml 会自动切换，也可手动）
rustup install 1.77.2

# 2. 解压 WebView2 109 到 src-tauri/WebView2/

# 3. 参考模板 Cargo.lock，用 cargo update --precise 冻结剩余传递依赖
#    （或直接基于模板 lock 逐项对齐本项目的额外依赖：winreg/zip/reqwest/walkdir/chrono）

# 4. 生成并冻结 lock，然后编译
cd src-tauri
cargo +1.77.2 build --locked --release --target x86_64-pc-windows-msvc

# 5. 打包
npm run tauri build
```

### 关键注意事项

- **仅 x64**：Win7 的 32 位（i686）目标社区反馈异常，建议只出 64 位。
- **WebView2 109 无安全更新**（已停止维护），需自担风险。
- **锁死 lock 后不要随意 `cargo update`**，否则会再次拉到 edition2024 的新版本。
- 网易我的世界本体在 Win7 的兼容性需另行实测。

## 五、版本冻结参考表（模板权威值）

| crate | 模板锁定版本 | MSRV |
|---|---|---|
| tauri | 2.9.5（本分支用 2.10.2，同为 1.77.2） | 1.77.2 |
| wry | 0.53.5 | — |
| webview2-com | 0.38.0 | 1.74 |
| tao | 0.34.5 | — |
| tauri-runtime-wry | 2.9.3 | — |
| tauri-build | 2.5.3 | 1.77.2 |
| darling | 0.21.3 | 1.56 |
| time | 0.3.41 | — |
| icu_* | 1.5.x | — |
| serde_with | 3.16.1 | — |
| url | 2.5.7 | — |
| tokio | 1.48.0 | 1.71 |
| uuid | 1.19.0 | 1.63 |
