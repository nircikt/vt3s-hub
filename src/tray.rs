//! Windows 系统托盘：**图标本体就是电量数字**，右键弹原生菜单（打开 / 版本 / 退出）。
//!
//! 32x32 输出：圆角深色底 + Segoe UI Bold 大号数字，缩到 16~24px 任务栏仍能直读
//! 100 / 85 / 7。底色按电量着色（正常深灰、偏低琥珀、告急红、充电绿）。
//! 只在电量/充电状态变化时重建图标；只走 Shell_NotifyIcon，不向 Explorer 跨进程发消息。

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use eframe::egui;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};

/// 超采样画布边长（先按 4 倍画，再盒式缩到 32x32，边缘才不糊）。
const S: u32 = 128;
/// 托盘图标实际边长。
const OUT: u32 = 32;

pub struct AppTray {
    icon: tray_icon::TrayIcon,
    last_text: Mutex<String>,
}

/// 菜单项 id（托盘菜单点击与主线程解耦，靠独立线程转发）
static OPEN_ID: OnceLock<MenuId> = OnceLock::new();
static QUIT_ID: OnceLock<MenuId> = OnceLock::new();
/// 托盘线程请求恢复窗口，主线程每帧消费一次
static RESTORE: AtomicBool = AtomicBool::new(false);

impl AppTray {
    pub fn new(initial_tooltip: &str) -> Option<Self> {
        let icon = battery_badge_icon(-1, false)?;

        // 右键菜单：与 A HUB / magpie 一致，第一项打开，中间灰色版本号，最后退出
        let open = MenuItem::new("打开 VT3S HUB", true, None);
        let version = MenuItem::new(format!("版本 {}", crate::app::APP_VERSION), false, None);
        let quit = MenuItem::new("退出", true, None);
        let menu = Menu::new();
        menu.append_items(&[
            &open,
            &PredefinedMenuItem::separator(),
            &version,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .ok()?;

        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip(initial_tooltip)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(true)
            .build()
            .ok()?;
        Some(Self {
            icon: tray,
            last_text: Mutex::new(initial_tooltip.to_string()),
        })
        .map(|t| {
            let _ = OPEN_ID.set(open.id().clone());
            let _ = QUIT_ID.set(quit.id().clone());
            t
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

}

/// 主线程每帧问一次：托盘那边有没有要求把窗口叫回来。
pub fn take_restore() -> bool {
    RESTORE.swap(false, Ordering::SeqCst)
}

/// 托盘动作独立线程：窗口收进托盘后 egui 不再出帧，所以点击/退出都在这里处理，
/// 直接走 Win32 把窗口显示出来并 request_repaint，不依赖 UI 循环。
pub fn start_actions(ctx: egui::Context) {
    std::thread::Builder::new()
        .name("vt3s-tray".to_string())
        .spawn(move || loop {
            let mut open = false;
            // 菜单点击（阻塞 300ms，避免空转）
            if let Ok(event) = MenuEvent::receiver().recv_timeout(Duration::from_millis(300)) {
                if Some(&event.id) == OPEN_ID.get() {
                    open = true;
                } else if Some(&event.id) == QUIT_ID.get() {
                    std::process::exit(0);
                }
            }
            while let Ok(event) = TrayIconEvent::receiver().try_recv() {
                match event {
                    TrayIconEvent::Click {
                        button: tray_icon::MouseButton::Left,
                        ..
                    }
                    | TrayIconEvent::DoubleClick { .. } => open = true,
                    _ => {}
                }
            }
            if open {
                RESTORE.store(true, Ordering::SeqCst);
                show_window();
                ctx.request_repaint();
            }
        })
        .ok();
}

/// 自检用：过 ms 毫秒后按托盘左键的路径把窗口叫回来。
pub fn sim_restore_after(ms: u64, ctx: egui::Context) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(ms));
        RESTORE.store(true, Ordering::SeqCst);
        show_window();
        ctx.request_repaint();
    });
}

/// 把主窗口显示并置前（窗口被隐藏 / 最小化都适用）。
fn show_window() {
    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void;
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;
    let title: Vec<u16> = "VT3S HUB\0".encode_utf16().collect();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
}

/// 生成托盘图标：数字即电量。
pub fn battery_badge_icon(battery: i32, charging: bool) -> Option<Icon> {
    let label = if (0..=100).contains(&battery) {
        battery.to_string()
    } else {
        "?".to_string()
    };
    let bg = if charging {
        [21, 96, 53, 255]
    } else if battery < 0 {
        [34, 35, 41, 255]
    } else if battery <= 15 {
        [130, 32, 32, 255]
    } else if battery <= 40 {
        [116, 76, 16, 255]
    } else {
        [22, 23, 28, 255]
    };
    let rgba = render_rgba(&label, bg);
    Icon::from_rgba(rgba, OUT, OUT).ok()
}

fn font_bytes() -> Option<&'static [u8]> {
    static CACHE: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
            // Segoe UI Bold 是 Windows 10/11 自带字体，三位数字也能保持粗壮可读。
            for name in ["segoeuib.ttf", "seguisb.ttf", "arialbd.ttf", "segoeui.ttf"] {
                let path = format!("{windir}\\Fonts\\{name}");
                if let Ok(bytes) = std::fs::read(&path) {
                    if !bytes.is_empty() {
                        return Some(bytes);
                    }
                }
            }
            None
        })
        .as_deref()
}

fn render_rgba(label: &str, bg: [u8; 4]) -> Vec<u8> {
    // 1) 文字掩码（超采样分辨率）
    let mask = text_mask(label);
    // 2) 圆角底 + 白字合成（straight alpha -> premultiplied 便于缩放）
    let mut canvas = vec![0f32; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            let cov = round_rect_coverage(x as f32 + 0.5, y as f32 + 0.5);
            let t = mask[(y * S + x) as usize] * cov;
            let a = t + cov * (1.0 - t);
            if a <= 0.0 {
                continue;
            }
            let i = ((y * S + x) * 4) as usize;
            for ch in 0..3 {
                let fg = 1.0f32; // 白字
                let bgc = bg[ch] as f32 / 255.0;
                let v = (fg * t + bgc * cov * (1.0 - t)) / a;
                canvas[i + ch] = v * a; // premultiplied
            }
            canvas[i + 3] = a;
        }
    }
    // 3) 盒式箱缩小到 32x32
    downscale(&canvas)
}

/// 诊断用：把几种电量状态导出成 32x32 RGBA，供放大检查（--tray-preview 目录）。
pub fn dump_preview(dir: &std::path::Path) -> std::io::Result<Vec<String>> {
    std::fs::create_dir_all(dir)?;
    let mut written = Vec::new();
    for (name, label, bg) in [
        ("100", "100", [22u8, 23, 28, 255]),
        ("85", "85", [22, 23, 28, 255]),
        ("7", "7", [130, 32, 32, 255]),
        ("unknown", "?", [34, 35, 41, 255]),
        ("charge", "64", [21, 96, 53, 255]),
    ] {
        let path = dir.join(format!("{name}.rgba"));
        std::fs::write(&path, render_rgba(label, bg))?;
        written.push(path.display().to_string());
    }
    Ok(written)
}

fn round_rect_coverage(px: f32, py: f32) -> f32 {
    let half = S as f32 / 2.0 - 2.0;
    let radius = 26.0;
    let cx = S as f32 / 2.0;
    let cy = S as f32 / 2.0;
    let qx = (px - cx).abs() - (half - radius);
    let qy = (py - cy).abs() - (half - radius);
    let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - radius;
    ((1.5 - d) / 1.5).clamp(0.0, 1.0)
}

fn downscale(src: &[f32]) -> Vec<u8> {
    let f = (S / OUT) as usize; // 4
    let mut out = vec![0u8; (OUT * OUT * 4) as usize];
    for oy in 0..OUT {
        for ox in 0..OUT {
            let mut acc = [0f32; 4];
            for sy in 0..f {
                for sx in 0..f {
                    let ix = (ox as usize * f + sx) as u32;
                    let iy = (oy as usize * f + sy) as u32;
                    let i = ((iy * S + ix) * 4) as usize;
                    for ch in 0..4 {
                        acc[ch] += src[i + ch];
                    }
                }
            }
            let n = (f * f) as f32;
            let a = acc[3] / n;
            let o = ((oy * OUT + ox) * 4) as usize;
            if a > 0.0 {
                for ch in 0..3 {
                    out[o + ch] = ((acc[ch] / n) / a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
            out[o + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn text_mask(label: &str) -> Vec<f32> {
    let Some(bytes) = font_bytes() else {
        return bitmap_mask(label);
    };
    let Ok(font) = FontRef::try_from_slice(bytes) else {
        return bitmap_mask(label);
    };

    // 先按 advance 估算字号，再按实际像素边界微调，保证三位数也塞得下。
    let probe = PxScale::from(100.0f32);
    let sf = font.as_scaled(probe);
    let mut adv = 0.0f32;
    for ch in label.chars() {
        adv += sf.h_advance(font.glyph_id(ch));
    }
    let per_px = (adv / 100.0).max(0.01);
    // 数字用等宽字形，1 两侧留白偏大：收紧 2% 字距后能把字号再放大一档
    let tighten = label.len() as f32 * 0.02;
    let mut size = (114.0 / (per_px - tighten)).min(100.0 / 0.72);

    let mut best = draw_text(&font, label, size);
    for _ in 0..6 {
        match bounds(&best) {
            Some((x0, y0, x1, y1)) if x1 - x0 <= 116 && y1 - y0 <= 104 => break,
            _ => {
                size *= 0.93;
                best = draw_text(&font, label, size);
            }
        }
    }
    center(&best)
}

fn draw_text(font: &FontRef<'_>, label: &str, size: f32) -> Vec<f32> {
    let mut mask = vec![0f32; (S * S) as usize];
    let scale = PxScale::from(size);
    let sf = font.as_scaled(scale);
    let mut total = 0.0f32;
    for ch in label.chars() {
        total += sf.h_advance(font.glyph_id(ch));
    }
    let n = label.chars().count() as f32;
    total -= size * 0.02 * (n - 1.0).max(0.0);
    let mut caret = (S as f32 - total) / 2.0;
    let baseline = S as f32 / 2.0 + (sf.ascent() + sf.descent()) / 2.0;
    for ch in label.chars() {
        let gid = font.glyph_id(ch);
        let glyph = gid.with_scale_and_position(scale, ab_glyph::point(caret, baseline));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bb = outlined.px_bounds();
            outlined.draw(|gx, gy, cov| {
                let px = bb.min.x as i32 + gx as i32;
                let py = bb.min.y as i32 + gy as i32;
                if px >= 0 && py >= 0 && (px as u32) < S && (py as u32) < S {
                    let idx = (py as u32 * S + px as u32) as usize;
                    if cov > mask[idx] {
                        mask[idx] = cov;
                    }
                }
            });
        }
        caret += sf.h_advance(gid) - size * 0.02;
    }
    mask
}

fn bounds(mask: &[f32]) -> Option<(i32, i32, i32, i32)> {
    let mut b: Option<(i32, i32, i32, i32)> = None;
    for y in 0..S as i32 {
        for x in 0..S as i32 {
            if mask[(y as u32 * S + x as u32) as usize] > 0.02 {
                b = Some(match b {
                    None => (x, y, x + 1, y + 1),
                    Some((x0, y0, x1, y1)) => {
                        (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1))
                    }
                });
            }
        }
    }
    b
}

/// 把字形整体平移到画布正中（数字没有下伸部，用包围盒居中才不偏）。
fn center(mask: &[f32]) -> Vec<f32> {
    let mut out = vec![0f32; (S * S) as usize];
    let Some((x0, y0, x1, y1)) = bounds(mask) else {
        return mask.to_vec();
    };
    let dx = (S as f32 / 2.0 - (x0 + x1) as f32 / 2.0).round() as i32;
    let dy = (S as f32 / 2.0 - (y0 + y1) as f32 / 2.0).round() as i32;
    for y in 0..S as i32 {
        for x in 0..S as i32 {
            let sx = x - dx;
            let sy = y - dy;
            if sx < 0 || sy < 0 || sx >= S as i32 || sy >= S as i32 {
                continue;
            }
            out[(y as u32 * S + x as u32) as usize] = mask[(sy as u32 * S + sx as u32) as usize];
        }
    }
    out
}

/// 没有可用系统字体时的兜底：5x7 位图字体放大铺满画布。
fn bitmap_mask(label: &str) -> Vec<f32> {
    const GLYPHS: [&[u8; 7]; 11] = [
        &[0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        &[0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        &[0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        &[0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        &[0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        &[0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        &[0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        &[0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        &[0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        &[0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        &[0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
    ];
    let n = label.chars().count() as i32;
    let scale = (104 / (n * 6).max(1)).clamp(2, 14);
    let text_w = (n * 6 - 1) * scale;
    let text_h = 7 * scale;
    let x0 = (S as i32 - text_w) / 2;
    let y0 = (S as i32 - text_h) / 2;
    let mut mask = vec![0f32; (S * S) as usize];
    for (i, ch) in label.chars().enumerate() {
        let g = match ch {
            '0'..='9' => GLYPHS[(ch as u8 - b'0') as usize],
            _ => GLYPHS[10],
        };
        for row in 0..7 {
            for col in 0..5 {
                if (g[row as usize] & (1 << (4 - col))) == 0 {
                    continue;
                }
                for sy in 0..scale {
                    for sx in 0..scale {
                        let px = x0 + (i as i32 * 6 + col) * scale + sx;
                        let py = y0 + row * scale + sy;
                        if px >= 0 && py >= 0 && px < S as i32 && py < S as i32 {
                            mask[(py as u32 * S + px as u32) as usize] = 1.0;
                        }
                    }
                }
            }
        }
    }
    mask
}

#[cfg(test)]
mod tests {
    /// 导出 32x32 RGBA 供人工放大检查：cargo test --release dump_tray_preview
    #[test]
    fn dump_tray_preview() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tray-preview");
        std::fs::create_dir_all(&dir).unwrap();
        for (name, label, bg) in [
            ("100", "100", [22u8, 23, 28, 255]),
            ("85", "85", [22, 23, 28, 255]),
            ("7", "7", [130, 32, 32, 255]),
            ("unknown", "?", [34, 35, 41, 255]),
            ("charge", "64", [21, 96, 53, 255]),
        ] {
            let rgba = super::render_rgba(label, bg);
            assert_eq!(rgba.len(), (super::OUT * super::OUT * 4) as usize);
            std::fs::write(dir.join(format!("{name}.rgba")), &rgba).unwrap();
        }
    }
}
