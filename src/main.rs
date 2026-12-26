//! VT3S HUB —— 雷柏 VT3S（VID 24AE）配置台，Rust + egui 单文件实现。
//!
//! 设计目标：轻量（单 exe、无运行时依赖）、快（工作线程串行访问 HID、UI 不阻塞）、
//! 诚实（读不到的数据显示「—」，不猜数字；不提供未验证的刷写入口）。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod hid;
mod link;
mod model;
mod offset;
mod pages;
mod sys;
mod theme;
#[cfg(windows)]
mod tray;
mod widgets;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // 崩了要留下证据：写 %TEMP%\vt3s-hub-panic.log
    std::panic::set_hook(Box::new(|info| {
        let path = std::env::temp_dir().join("vt3s-hub-panic.log");
        let body = format!(
            "{}\n{}",
            info,
            std::backtrace::Backtrace::force_capture()
        );
        let _ = std::fs::write(path, body);
    }));
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--diag") {
        let path = args
            .get(pos + 1)
            .cloned()
            .unwrap_or_else(|| "hid-diag.txt".to_string());
        let text = hid::diag();
        let _ = std::fs::write(&path, text);
        return Ok(());
    }
    // 诊断：导出托盘电量图标（32x32 RGBA）到指定目录，便于放大核对
    if let Some(pos) = args.iter().position(|a| a == "--tray-preview") {
        let dir = args
            .get(pos + 1)
            .cloned()
            .unwrap_or_else(|| "tray-preview".to_string());
        if let Ok(paths) = tray::dump_preview(std::path::Path::new(&dir)) {
            for p in paths {
                println!("{p}");
            }
        }
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VT3S HUB")
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([1080.0, 720.0])
            .with_icon(load_icon()),
        vsync: true,
        ..Default::default()
    };
    eframe::run_native(
        "VT3S HUB",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}

/// 任务栏/窗口图标：使用官方 256x256 RGBA 帧；尺寸异常时回退到程序化绘制
fn load_icon() -> egui::IconData {
    const SIZE: u32 = 256;
    let bytes = include_bytes!("../assets/icon_256.rgba");
    if bytes.len() == (SIZE * SIZE * 4) as usize {
        return egui::IconData {
            rgba: bytes.to_vec(),
            width: SIZE,
            height: SIZE,
        };
    }
    load_icon_fallback()
}

fn load_icon_fallback() -> egui::IconData {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    // 圆角方块 + 内嵌鼠标轮廓的极简图标
    for y in 0..size {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let d = (dx * dx + dy * dy).sqrt();
            let inside = d < 15.0;
            if inside {
                rgba[i] = 0xec;
                rgba[i + 1] = 0x73;
                rgba[i + 2] = 0x47;
                rgba[i + 3] = 0xff;
            }
            // 白色鼠标形状（竖向椭圆 + 中缝）
            let in_mouse = (dx / 5.0).powi(2) + (dy / 8.0).powi(2) < 1.0;
            if in_mouse {
                rgba[i] = 0xff;
                rgba[i + 1] = 0xff;
                rgba[i + 2] = 0xff;
                rgba[i + 3] = 0xff;
            }
            if in_mouse && dy < 0.0 && dx.abs() < 0.7 {
                rgba[i] = 0xec;
                rgba[i + 1] = 0x73;
                rgba[i + 2] = 0x47;
            }
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}
