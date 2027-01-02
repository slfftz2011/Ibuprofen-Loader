//! WebView2 运行时检测与缺失引导（仅 Windows）。
//!
//! loader 分支不内置 WebView2，依赖系统安装；win7 分支通过 `fixedRuntime`
//! 内置运行库。启动前统一在此检测，缺失时弹出中文提示框引导用户安装，
//! 避免用户面对 WebView2Loader 的英文报错。

/// WebView2 Evergreen Runtime 注册表键（固定 AppUserModelId GUID）。
const EVERGREEN_KEY: &str =
    r"Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

/// 检测 WebView2 运行时是否可用。
///
/// 两种来源均视为可用：
/// 1. 系统安装了 Evergreen Runtime（注册表存在 `pv` 值）；
/// 2. 应用目录内置了 WebView2（fixedRuntime 模式，存在 `WebView2Loader.dll`）。
pub fn is_webview2_available() -> bool {
    if evergreen_runtime_installed() {
        return true;
    }
    bundled_loader_exists()
}

/// 检测注册表是否有 Evergreen Runtime 安装记录。
fn evergreen_runtime_installed() -> bool {
    use winreg::enums::*;
    use winreg::RegKey;

    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        if let Ok(key) = RegKey::predef(root).open_subkey(EVERGREEN_KEY) {
            if key.get_value::<String, _>("pv").is_ok() {
                return true;
            }
        }
    }
    false
}

/// 检测应用目录是否内置 WebView2（fixedRuntime 模式）。
fn bundled_loader_exists() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("WebView2Loader.dll")))
        .map(|p| p.exists())
        .unwrap_or(false)
}

/// 弹出中文提示框，返回用户是否选择「前往下载」。
pub fn show_missing_runtime_dialog() -> bool {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONWARNING, MB_YESNO};

    let result = unsafe {
        MessageBoxW(
            None,
            w!("检测到系统缺少 Microsoft Edge WebView2 运行时，Ibuprofen Loader 无法启动。\n\n是否前往微软官网下载安装？\n（安装完成后重新启动本程序即可）"),
            w!("Ibuprofen Loader - 缺少 WebView2 运行时"),
            MB_YESNO | MB_ICONWARNING,
        )
    };

    result == IDYES
}

/// 用默认浏览器打开 WebView2 下载页面。
pub fn open_download_page() {
    use windows::core::w;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("https://developer.microsoft.com/microsoft-edge/webview2/"),
            w!(""),
            w!(""),
            SW_SHOWNORMAL,
        );
    }
}
