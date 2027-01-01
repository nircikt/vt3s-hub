#![allow(dead_code)]
// 系统设置小工具：读写成对提供，读取侧暂未接线
//! Windows 系统侧设置（指针速度、双击间隔）—— 只调 SystemParametersInfo，不写注册表以外的任何东西。
use std::ffi::c_void;

const SPI_GETMOUSESPEED: u32 = 0x0070;
const SPI_SETMOUSESPEED: u32 = 0x0071;
const SPI_GETMOUSE: u32 = 0x0003;
const SPI_SETMOUSE: u32 = 0x0004;

#[link(name = "user32")]
extern "system" {
    fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, win_ini: u32) -> i32;
}

pub fn get_mouse_speed() -> u32 {
    let mut value: u32 = 10;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETMOUSESPEED,
            0,
            &mut value as *mut u32 as *mut c_void,
            0,
        )
    };
    if ok == 0 {
        10
    } else {
        value.clamp(1, 20)
    }
}

pub fn set_mouse_speed(speed: u32) -> bool {
    let v = speed.clamp(1, 20);
    let ok = unsafe { SystemParametersInfoW(SPI_SETMOUSESPEED, 0, v as usize as *mut c_void, 3) };
    ok != 0
}

/// 读取 Windows「提高指针精确度」是否开启（加速曲线第三项非 0 即开启）。
pub fn pointer_accel_enabled() -> bool {
    let mut params: [i32; 3] = [0, 0, 0];
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETMOUSE,
            0,
            params.as_mut_ptr() as *mut c_void,
            0,
        )
    };
    // 第三项是加速系数；为 0 就表示系统没有加速（阈值项不影响判断）
    ok == 0 || params[2] != 0
}

/// 关闭系统指针加速（把双击阈值/加速参数清零），让板载 DPI 成为唯一变量
pub fn disable_pointer_accel(off: bool) -> bool {
    // int[3] = { 门限1, 门限2, 加速 }; 全 0 = 关闭加速
    let mut params: [i32; 3] = [0, 0, 0];
    if !off {
        params = [6, 10, 1];
    }
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETMOUSE,
            0,
            params.as_mut_ptr() as *mut c_void,
            3,
        )
    };
    ok != 0
}
