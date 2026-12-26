//! Windows 系统托盘：常驻官方图标，图标右下角直接显示实时电量数字（一眼可见）。
//! 不依赖悬停提示：64x64 官方鼠标图标 + 深色电量角标（充电中绿色，未知显示 ?）。

use std::sync::Mutex;
use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};

const BASE_ICON: &[u8] = include_bytes!("../assets/icon_256.rgba");
const SIZE: u32 = 256;

pub struct AppTray {
    icon: tray_icon::TrayIcon,
    last_text: Mutex<String>,
}

impl AppTray {
    pub fn new(initial_tooltip: &str) -> Option<Self> {
        let icon = battery_badge_icon(-1, false)?;
        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip(initial_tooltip)
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(false)
            .build()
            .ok()?;
        Some(Self {
            icon: tray,
            last_text: Mutex::new(initial_tooltip.to_string()),
        })
    }

    pub fn set_icon(&self, icon: Icon) -> Result<(), tray_icon::Error> {
        self.icon.set_icon(Some(icon))
    }

    /// 电量文本变化时更新托盘 tooltip；不变则直接返回，避免每帧调用 Shell_NotifyIcon。
    pub fn update_text(&self, text: &str) {
        if let Ok(mut last) = self.last_text.lock() {
            if *last == text {
                return;
            }
            *last = text.to_string();
        }
        let _ = self.icon.set_tooltip(Some(text));
    }

    /// 返回本帧托盘点击恢复窗口的请求。
    pub fn take_activate(&self) -> bool {
        let rx = TrayIconEvent::receiver();
        let mut activate = false;
        while let Ok(event) = rx.try_recv() {
            if let TrayIconEvent::Click { button: tray_icon::MouseButton::Left, .. } = event {
                activate = true;
            }
        }
        activate
    }
}

/// 32x32 托盘图标：左半官方鼠标轮廓，右半大号电量数字（一眼可见，不依赖悬停）。
pub fn battery_badge_icon(battery: i32, charging: bool) -> Option<Icon> {
    let base = load_base_128();
    // Windows 托盘实际以 16~32px 显示：必须在 32x32 画布上画满宽度的大数字，
    // 图标缩到 16px 时仍能直接读出 100 / 85 / ?，不依赖悬停提示。
    let s = 32i32;
    let scale = 3i32;
    // 先将官方鼠标轮廓缩到 32x32 并裁到左侧 16px，把右侧 16px 留给数字
    let mut small = vec![0u8; (s * s * 4) as usize];
    for y in 0..s {
        for x in 0..(s / 2) {
            let sx = (x as f32 + 0.5) * 2.0;
            let sy = (y as f32 + 0.5) * 2.0;
            let px = sx.floor().clamp(0.0, 127.0) as usize;
            let py = sy.floor().clamp(0.0, 127.0) as usize;
            let si = ((py * 128 + px) * 4) as usize;
            let di = ((y * s + x) * 4) as usize;
            small[di..di + 4].copy_from_slice(&base[si..si + 4]);
        }
    }
    // 深绿色/深灰底：电池数字区铺满右半边
    let x0 = 16;
    for y in 0..s {
        for x in x0..s {
            let di = ((y * s + x) * 4) as usize;
            let bg = if charging { [22, 163, 74, 255] } else { [18, 18, 22, 255] };
            small[di..di + 4].copy_from_slice(&bg);
        }
    }
    let label = if battery >= 0 && battery <= 100 {
        battery.to_string()
    } else {
        "?".to_string()
    };
    let ch_w = 5 * scale;
    let text_w = label.len() as i32 * ch_w;
    let tx = x0 + (16 - text_w) / 2;
    let ty = (s - 7 * scale) / 2;
    draw_digits_5x7(&mut small, s, &label, tx, ty, scale);
    Icon::from_rgba(small, s as u32, s as u32).ok()
}

fn load_base_128() -> Vec<u8> {
    // 先在 128x128 上合成徽标再缩到 64x64，保持笔划清晰不糊
    let n = 128usize;
    let mut out = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let sx = (x as f32 + 0.5) * (SIZE as f32 / n as f32) - 0.5;
            let sy = (y as f32 + 0.5) * (SIZE as f32 / n as f32) - 0.5;
            let x0 = sx.floor().clamp(0.0, (SIZE - 1) as f32) as usize;
            let y0 = sy.floor().clamp(0.0, (SIZE - 1) as f32) as usize;
            let x1 = (x0 + 1).min((SIZE - 1) as usize);
            let y1 = (y0 + 1).min((SIZE - 1) as usize);
            let fx = sx - x0 as f32;
            let fy = sy - y0 as f32;
            let at = |px: usize, py: usize| -> [f32; 4] {
                let i = ((py * SIZE as usize + px) * 4) as usize;
                [
                    BASE_ICON[i] as f32,
                    BASE_ICON[i + 1] as f32,
                    BASE_ICON[i + 2] as f32,
                    BASE_ICON[i + 3] as f32,
                ]
            };
            let a = at(x0, y0);
            let b = at(x1, y0);
            let c = at(x0, y1);
            let d = at(x1, y1);
            let o = ((y * n + x) * 4) as usize;
            for ch in 0..4 {
                let top = a[ch] * (1.0 - fx) + b[ch] * fx;
                let bot = c[ch] * (1.0 - fx) + d[ch] * fx;
                out[o + ch] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

fn draw_digits_5x7(rgba: &mut [u8], stride: i32, text: &str, x: i32, y: i32, scale: i32) {
    // 5x7 位图字体：0-9 与 ?
    const GLYPHS: [&[u8; 7]; 11] = [
        &[0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E], // 0
        &[0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E], // 1
        &[0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F], // 2
        &[0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E], // 3
        &[0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02], // 4
        &[0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E], // 5
        &[0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E], // 6
        &[0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08], // 7
        &[0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E], // 8
        &[0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C], // 9
        &[0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04], // ?
    ];
    let mut pen_x = x;
    for ch in text.chars() {
        let glyph = match ch {
            '0'..='9' => GLYPHS[(ch as u8 - b'0') as usize],
            _ => GLYPHS[10],
        };
        for row in 0..7 {
            for col in 0..5 {
                if (glyph[row] & (1 << (4 - col))) != 0 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = pen_x + col * scale + sx;
                            let py = y + row as i32 * scale + sy;
                            if px >= 0 && px < stride && py >= 0 && py < stride {
                                let i = ((py * stride + px) * 4) as usize;
                                rgba[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                            }
                        }
                    }
                }
            }
        }
        pen_x += 6 * scale;
    }
}

/// Windows 通知区域「显示隐藏的图标」中附着的原生 tooltip 文本。
/// 通过遍历 Shell_TrayWnd -> TrayNotifyWnd -> SysPager -> ToolbarWindow32，
/// 读取每个按钮的 TB_GETTEXTW，找出本应用的托盘项并写入电量文本。
#[cfg(windows)]
pub fn set_native_tray_tooltip(app_name: &str, battery_text: &str) {
    use windows_sys::Win32::Foundation::LPARAM;
    use windows_sys::Win32::UI::Controls::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let wide = |s: &str| -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    };
    unsafe {
        let tray = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if tray.is_null() {
            return;
        }
        let notify = FindWindowExW(tray, std::ptr::null_mut(), wide("TrayNotifyWnd").as_ptr(), std::ptr::null());
        if notify.is_null() {
            return;
        }
        let mut pager = FindWindowExW(notify, std::ptr::null_mut(), wide("SysPager").as_ptr(), std::ptr::null());
        if pager.is_null() {
            pager = notify;
        }
        let mut bar = FindWindowExW(pager, std::ptr::null_mut(), wide("ToolbarWindow32").as_ptr(), std::ptr::null());
        while !bar.is_null() {
            let count = SendMessageW(bar, TB_BUTTONCOUNT, 0, 0) as i32;
            for i in 0..count {
                let mut info: TBBUTTON = std::mem::zeroed();
                if SendMessageW(bar, TB_GETBUTTON, i as usize, &mut info as *mut _ as LPARAM) == 0 {
                    continue;
                }
                let mut buf = [0u16; 256];
                let mut tc: TBBUTTONINFOW = std::mem::zeroed();
                tc.cbSize = std::mem::size_of::<TBBUTTONINFOW>() as u32;
                tc.dwMask = TBIF_TEXT;
                tc.pszText = buf.as_mut_ptr();
                tc.cchText = buf.len() as i32;
                let len = SendMessageW(bar, TB_GETBUTTONINFOW, info.idCommand as usize, &mut tc as *mut _ as LPARAM) as usize;
                if len == 0 || len >= buf.len() {
                    continue;
                }
                let cur = String::from_utf16_lossy(&buf[..len]);
                if !cur.contains(app_name) {
                    continue;
                }
                let desired = format!("{} · {}", app_name, battery_text);
                let mut desired_wide = wide(&desired);
                let mut tc2: TBBUTTONINFOW = std::mem::zeroed();
                tc2.cbSize = std::mem::size_of::<TBBUTTONINFOW>() as u32;
                tc2.dwMask = TBIF_TEXT;
                tc2.pszText = desired_wide.as_mut_ptr();
                SendMessageW(bar, TB_SETBUTTONINFOW, info.idCommand as usize, &mut tc2 as *mut _ as LPARAM);
                return;
            }
            bar = FindWindowExW(pager, bar, wide("ToolbarWindow32").as_ptr(), std::ptr::null());
        }
    }
}
