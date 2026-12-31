//! 开机自启：HKCU\Software\Microsoft\Windows\CurrentVersion\Run（当前用户，无需管理员权限）。
use std::ffi::OsString;
use std::os::windows::ffi::OsStrExt;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "VT3S HUB";

fn exe_command() -> Option<String> {
    let path = std::env::current_exe().ok()?;
    let s = path.to_string_lossy().to_string();
    Some(format!("\"{s}\""))
}

pub fn is_enabled() -> bool {
    let Ok(key) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(RUN_KEY) else {
        return false;
    };
    let Ok(cur): Result<String, _> = key.get_value(VALUE_NAME) else {
        return false;
    };
    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    cur.to_lowercase().contains(&exe)
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    let root = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let (key, _) = root
        .create_subkey(RUN_KEY)
        .map_err(|e| format!("打开启动项失败：{e}"))?;
    if enable {
        let cmd = exe_command().ok_or_else(|| "无法确定程序路径".to_string())?;
        key.set_value(VALUE_NAME, &cmd)
            .map_err(|e| format!("写入启动项失败：{e}"))?;
    } else {
        let _ = key.delete_value(VALUE_NAME);
    }
    Ok(())
}

#[allow(dead_code)]
fn _wide(s: &str) -> Vec<u16> {
    OsString::from(s).encode_wide().chain(Some(0)).collect()
}
