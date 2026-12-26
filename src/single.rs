//! 单实例守卫：HID 状态端点同一时刻只喂一个读取者，开第二个窗口就会让
//! 新窗口永远读不到电量（界面显示「电量 —」）。这里用命名互斥体拦住第二个进程，
//! 并把已经在跑的窗口拉到前台。

#![cfg(windows)]

use std::ffi::c_void;

type Handle = *mut c_void;

#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(sa: *const c_void, owner: i32, name: *const u16) -> Handle;
    fn GetLastError() -> u32;
    fn CloseHandle(h: Handle) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(cb: extern "system" fn(Handle, isize) -> i32, param: isize) -> i32;
    fn IsWindowVisible(h: Handle) -> i32;
    fn GetWindowTextW(h: Handle, buf: *mut u16, max: i32) -> i32;
    fn ShowWindow(h: Handle, cmd: i32) -> i32;
    fn SetForegroundWindow(h: Handle) -> i32;
}

const ERROR_ALREADY_EXISTS: u32 = 183;
const SW_RESTORE: i32 = 9;

/// 拿到单实例所有权返回 true；已有实例在跑就把它的窗口拉到前台并返回 false。
pub fn acquire() -> bool {
    let name: Vec<u16> = "Local\\VT3S-HUB-SINGLE-INSTANCE\0".encode_utf16().collect();
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if handle.is_null() {
            // 互斥体建不出来就放行，别因为守卫挂掉整个程序
            return true;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(handle);
            focus_existing();
            return false;
        }
    }
    true
}

/// 找到标题为 VT3S HUB 的已有窗口，还原并置前
fn focus_existing() {
    extern "system" fn cb(h: Handle, _param: isize) -> i32 {
        unsafe {
            if IsWindowVisible(h) == 0 {
                return 1;
            }
            let mut buf = [0u16; 64];
            let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
            if n > 0 {
                let title = String::from_utf16_lossy(&buf[..n as usize]);
                if title == "VT3S HUB" {
                    ShowWindow(h, SW_RESTORE);
                    SetForegroundWindow(h);
                    return 0;
                }
            }
            1
        }
    }
    unsafe {
        EnumWindows(cb, 0);
    }
}
