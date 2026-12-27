# Windows 7 兼容分支说明（win7）

本分支（`win7`）的目标：让 Ibuprofen Loader 运行在 **Windows 7 SP1（x64）** 上。

## 一、核心结论

1. **Tauri 本身支持 Win7**：`tauri 2.10.2` 是最后一个 MSRV 为 `1.77.2` 的版本（`2.12` 起官方放弃 Win7，MSRV 提到 1.90）。
2. **真正的问题不在 Tauri 版本，而在依赖冻结**：2026 年的 `cargo update` 会把大量传递依赖拉到 `edition2024` / MSRV `1.82~1.94` 的新版本，而这些版本 **cargo 1.77.2 连 manifest 都解析不了**（`feature edition2024 is required`）。
3. **本分支现已完成 Windows x64 依赖冻结**：`x86_64-pc-windows-msvc` 平台依赖图内 **368 个包**全部满足 `edition <= 2021` 且 `rust-version <= 1.77.2`（或未声明），并已用 `cargo +1.77.2 metadata --filter-platform x86_64-pc-windows-msvc` 实测可完整解析（exit 0）。全平台 lock 中另有 wasm32-wasi-p2 专属依赖（`wasip2`/`wit-bindgen`，edition2024），但它们**不参与 Windows 构建**。

## 二、三个硬约束（缺一不可）

| 约束 | 值 | 原因 |
|---|---|---|
| WebView2 | **109**（fixed runtime 随包分发） | Win7 装不了 ≥110；109 是最后支持 Win7 的版本 |
| Rust 工具链 | **1.77.2** | 最后一个内置 Win7 支持的 Rust 版本（已写入 `rust-toolchain.toml`） |
| 依赖 lock | 全部 **MSRV ≤ 1.77、edition ≤ 2021** | 见上，已全部冻结 |

## 三、本分支已完成的工作

### 1. `src-tauri/rust-toolchain.toml`
锁定 `channel = "1.77.2"`，target `x86_64-pc-windows-msvc`。

### 2. `src-tauri/tauri.conf.json`
`bundle.windows.webviewInstallMode` 设为 `fixedRuntime`，指向 `./WebView2`。

> 需手动把 WebView2 109 运行时解压到 `src-tauri/WebView2/`（见第四节收尾步骤）。

### 3. `src-tauri/Cargo.toml`（关键 pin，均为 MSRV ≤ 1.77）

| 依赖 | 版本 | MSRV | 说明 |
|---|---|---|---|
| `tauri` | `=2.10.2` | 1.77.2 | 最后支持 Win7 的 Tauri 版本 |
| `tauri-build` | `=2.6.3` | 1.77.2 | 2.7.0 起 MSRV 提到 1.90 |
| `tauri-plugin-opener` | `=2.2.0` | — | zbus 4.4（配合 async-io 降级） |
| `open` | `=5.2.0` | 声明 1.62，**实际 1.79** | 5.3.0+ 用了 `std::path::absolute`（见第六节第 5 条） |
| `tauri-plugin-dialog` | `=2.6.0` | 1.77.2 | |
| `tauri-plugin-fs` | `=2.5.0` | 1.77.2 | |
| `tauri-plugin-shell` | `=2.3.0` | 1.77.2 | 2.5.0 起 MSRV 1.90 |
| `tokio` | `=1.48.0` | 1.71 | |
| `uuid` | `=1.19.0` | 1.63 | |
| `rust-version` | `1.77` | — | 声明项目 MSRV |

`Cargo.lock` 内已进一步锁定 Tauri 子 crate：`tauri-runtime 2.10.1`、`tauri-runtime-wry 2.10.1`、`tauri-utils 2.9.3`、`tauri-macros 2.6.0`、`tauri-codegen 2.6.0`、`tauri-plugin 2.6.3`、`wry 0.54.4`、`webview2-com 0.38.2`、`tao 0.34.8`。

### 4. wasm32-only 依赖的 MSRV 冻结（`Cargo.toml`）

`js-sys` / `web-sys` / `wasm-bindgen` 家族最新版 MSRV 升到 1.81，虽与 Win7 x64 构建无关（仅 wasm32 目标），但为让 wasm32 目标将来也能在 Rust 1.77.2 下构建，在 `[target.'cfg(target_arch = "wasm32")'.dependencies]` 下做了精确 pin：

```toml
js-sys = "=0.3.105"
wasm-bindgen = "=0.2.128"
wasm-bindgen-futures = "=0.4.78"
web-sys = "=0.3.105"
```

### 5. 自动解析脚本 `scripts/win7-dep-resolver.py`

新增依赖链解析脚本，用于「依赖漂移」后重新找出最新可用兼容链：

```bash
# 分析当前依赖图，输出每个坏依赖的最新兼容版本 + cargo update 命令
python3 scripts/win7-dep-resolver.py --cargo +1.99.1

# 复用已导出的 metadata JSON（离线）
cargo +1.99.1 metadata --format-version 1 > /tmp/meta.json
python3 scripts/win7-dep-resolver.py --json /tmp/meta.json
```

判定标准：`edition ∈ {2015,2018,2021}` 且 `rust-version ≤ 1.77.2`（或未声明）。另内置 `KNOWN_BAD_DECLARATIONS` 名单（如 `open`），识别「声明 MSRV 合规但实际用了更新 Rust API」的依赖。查询结果缓存于 `/tmp/cratesio_cache/`。

### 6. 前端 `package.json`
`@tauri-apps/api` / `@tauri-apps/cli` / 插件使用 `^2` 宽松约束（npm 的 `@tauri-apps/*` 版本号与 Rust crate 并不同步——Rust 有 `2.10.2`，但 npm 侧 `2.10.x` 只有 `2.10.0/2.10.1`，硬写 `~2.10.2` 会导致 `npm ci` 报 `ETARGET`）。前端 JS 包不受 Win7/MSRV 约束，`^2` 即可与后端 `tauri 2.10.2` 兼容。

## 四、构建方式（CI 已自动化，本地可选）

CI（`.github/workflows/build-release.yml` 的 `build-win7` job）已自动化「下载 WebView2 109 → Rust 1.77.2 编译 → NSIS 打包 → 上传 release」全流程。本地手动构建可参照：

```powershell
# 1. 安装 Rust 1.77.2（rust-toolchain.toml 会自动切换，也可手动）
rustup install 1.77.2

# 2. 下载并解压 WebView2 109 到 src-tauri/WebView2/
#    https://github.com/westinyang/WebView2RuntimeArchive/releases/tag/109.0.1518.78
#    取 Microsoft.WebView2.FixedVersionRuntime.109.0.1518.78.x64.cab

# 3. 编译（--locked 使用已冻结的 Cargo.lock，勿省略）
cd src-tauri
cargo +1.77.2 build --locked --release --target x86_64-pc-windows-msvc

# 4. 打包
npm run tauri build
```

### 关键注意事项

- **仅 x64**：Win7 的 32 位（i686）目标社区反馈异常，建议只出 64 位。
- **WebView2 109 无安全更新**（已停止维护），需自担风险。
- **锁死 lock 后不要随意 `cargo update`**：全量 `cargo update` 会把依赖重新拉到 edition2024 / MSRV>1.77 的新版。若确需更新，只对单个 crate 用 `cargo update -p <name>@<旧版> --precise <新版>`，并配合 `scripts/win7-dep-resolver.py` 复查。
- **`getrandom` 不得低于 0.3.4**：0.3.0~0.3.3 在 Win7 上会因 `ProcessPrng` 崩溃（见第六节第 6 条），0.3.4 起自动兼容。
- 网易我的世界本体在 Win7 的兼容性需另行实测。

## 五、版本冻结参考表（本分支实际锁定值）

| crate | 锁定版本 | edition | MSRV |
|---|---|---|---|
| tauri | 2.10.2 | 2021 | 1.77.2 |
| tauri-build | 2.6.3 | 2021 | 1.77.2 |
| tauri-runtime / -wry | 2.10.1 | 2021 | 1.77.2 |
| tauri-utils | 2.9.3 | 2021 | 1.77.2 |
| wry | 0.54.4 | 2021 | — |
| webview2-com | 0.38.2 | 2021 | 1.74 |
| tao | 0.34.8 | 2021 | — |
| windows | 0.61.3 | 2021 | ≤1.71 |
| windows-sys | 0.61.2（最高，无 0.101） | 2021 | 1.71 |
| windows-core | 0.61.2 | 2021 | ≤1.71 |
| windows-link | 0.2.1（无 0.101） | 2021 | ≤1.71 |
| toml | 1.0.7+spec-1.1.0 | 2021 | 1.76 |
| toml_edit | 0.23.10+spec-1.0.0 | 2021 | 1.76 |
| toml_datetime | 1.0.1+spec-1.1.0 | 2021 | 1.76 |
| serde_spanned | 1.0.4 | 2021 | ≤1.76 |
| getrandom | 0.3.4 | 2021 | 1.63（rustc<1.78 自动用 RtlGenRandom） |
| async-io | 2.6.0 | 2021 | 1.71 |
| async-lock | 3.4.1 | 2021 | 1.60 |
| async-fs | 2.2.0 | 2021 | 1.71 |
| async-signal | 0.2.13 | 2021 | 1.71 |
| polling | 3.11.0 | 2021 | 1.71 |
| zbus | 4.4.0 | 2021 | ≤1.70 |
| time | 0.3.41 | 2021 | — |
| icu_normalizer / icu_locid | 1.5.0 | 2021 | — |
| indexmap | 2.11.4 | 2021 | ≤1.77 |
| reqwest | 0.12.28 / 0.13.3 | 2021 | 1.64 |
| native-tls | 0.2.13 | 2021 | ≤1.77 |
| open | 5.2.0 | 2018 | 声明 1.62，实际 ≤1.77（5.3.0+ 用 1.79 API） |
| openssl | 0.10.78 | 2021 | ≤1.77 |
| tokio | 1.48.0 | 2021 | 1.71 |
| uuid | 1.19.0 | 2021 | 1.63 |
| serde_with | 3.16.1 | 2021 | — |
| darling | 0.21.3 | 2021 | 1.56 |
| url | 2.5.7 | 2021 | — |
| plist | 1.7.4 | 2021 | ≤1.77 |
| cargo_metadata | 0.19.0 | 2021 | ≤1.77 |
| js-sys / web-sys | 0.3.105 | 2021 | 1.77 |
| wasm-bindgen | 0.2.128 | 2021 | 1.77 |
| wasip2 / wit-bindgen / r-efi | wasm/uefi 专属，不参与 Windows 构建 | — | — |

## 六、关键降级链（为什么会踩坑）

历史上导致 `edition2024` / MSRV 超标，或导致 Win7 运行时崩溃的六条主链，已全部处理：

1. **toml 链**：`tauri-build → tauri-winres → embed-resource → toml ^1`，`toml 1.2.x` 起用 edition2024。→ 锁定 `toml 1.0.7` + 子 crate。
2. **windows-sys 链**：`tauri-plugin-opener → zbus → async-io 2.7 → windows-sys 0.101`（edition2024）。→ 降级 `async-io 2.6.0` / `async-signal 0.2.13` / `polling 3.11.0`。
3. **wit-bindgen 链（wasm 专属，不影响 Windows）**：`getrandom 0.3.4 → wasip2 → wit-bindgen 0.57`（edition2024，仅 wasm32-wasi-p2 目标）。这些依赖**不参与 Windows x64 构建**，用 `cargo metadata --filter-platform x86_64-pc-windows-msvc` 验证即可（全平台解析才会误报 edition2024）。→ 保持 `getrandom 0.3.4`，不降级。
4. **wasm-bindgen 链**：`js-sys/web-sys/wasm-bindgen` 最新版 MSRV 1.81。→ `Cargo.toml` 目标级精确 pin。
5. **open 链（声明 MSRV 有误）**：`tauri-plugin-opener 2.2.0 → open ^5`，`open 5.3.0` 起在 `windows.rs` 使用 `std::path::absolute`（Rust 1.79 才稳定），但作者声明 MSRV 仍是 1.62，`cargo metadata` 无法发现，直到真正编译到才报 `E0658`。→ 显式 pin `open = "=5.2.0"`，并在 `scripts/win7-dep-resolver.py` 加入 `KNOWN_BAD_DECLARATIONS` 名单，防止这类「声明合规、实际不兼容」的依赖再次漏网。

6. **ProcessPrng 链（Win7 启动崩溃的元凶）**：`getrandom 0.3.0~0.3.3` 在 Windows 上默认链接 `bcryptprimitives.dll` 的 `ProcessPrng`（Windows 10 1809 才引入），导致 Win7 双击即报「无法定位程序输入点 ProcessPrng 于动态链接库 bcryptprimitives.dll」。`getrandom 0.3.4` 起在 `build.rs` 检测到 rustc < 1.78 时自动设置 `getrandom_backend="windows_legacy"`（改用 advapi32 的 `RtlGenRandom`/`SystemFunction036`，XP 起支持）。→ 升级 `getrandom 0.3.1 → 0.3.4`（`^0.3` 约束内自然选中，Rust 1.77.2 命中 legacy 分支）。
