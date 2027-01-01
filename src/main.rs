//! VT3S HUB —— 雷柏 VT3S（VID 24AE）配置台，Rust + egui 单文件实现。
//!
//! 设计目标：轻量（单 exe、无运行时依赖）、快（工作线程串行访问 HID、UI 不阻塞）、
//! 诚实（读不到的数据显示「—」，不猜数字；不提供未验证的刷写入口）。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod firmware_update;
mod anim;
mod macros;
mod hid;
mod link;
mod model;
mod pages;
mod presets;
mod selftest;
mod single;
mod sys;
mod theme;
#[cfg(windows)]
mod tray;
mod update;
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
    if args.iter().any(|a| a == "--selftest") {
        let report = selftest::run_report();
        print!("{report}");
        let _ = std::fs::write(std::env::temp_dir().join("vt3s-hub-selftest.txt"), &report);
        if !report.contains("RESULT=ALL_PASS") { std::process::exit(2); }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--diag") {
        let path = args
            .get(pos + 1)
            .cloned()
            .unwrap_or_else(|| "hid-diag.txt".to_string());
        let mut text = hid::diag();
        if let Ok(dev) = hid::Hid::open() {
            text.push_str("---- firmware probe ----\n");
            text.push_str(&dev.probe_firmware());
        }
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
    // 验收/排障：检查 GitHub 最新版本，写入报告后退出（GUI 子系统没有控制台）
    if let Some(pos) = args.iter().position(|a| a == "--check-update") {
        let out = args
            .get(pos + 1)
            .filter(|s| !s.starts_with("--"))
            .cloned()
            .unwrap_or_else(|| {
                std::env::temp_dir()
                    .join("vt3s-hub-check-update.txt")
                    .display()
                    .to_string()
            });
        let mut report = String::new();
        match update::check_now() {
            Ok(r) => {
                let current = update::current_version();
                report.push_str(&format!("current={current}\n"));
                report.push_str(&format!("latest={}\n", r.version));
                report.push_str(&format!("tag={}\n", r.tag));
                report.push_str(&format!("setup={}\n", r.url));
                report.push_str(&format!("size={}\n", r.size));
                report.push_str(&format!(
                    "digest={}\n",
                    r.digest.as_deref().unwrap_or("")
                ));
                report.push_str(&format!(
                    "newer={}\n",
                    update::is_newer(&r.version, &current)
                ));
            }
            Err(e) => {
                report.push_str(&format!("error={e}\n"));
            }
        }
        let _ = std::fs::write(&out, &report);
        print!("{report}");
        if report.starts_with("error=") {
            std::process::exit(2);
        }
        return Ok(());
    }
    // 验收/排障：检查 + 下载 + 静默覆盖安装（正常使用时由界面按钮触发）
    if let Some(pos) = args.iter().position(|a| a == "--self-update") {
        let log_path = args
            .get(pos + 1)
            .filter(|s| !s.starts_with("--"))
            .cloned()
            .unwrap_or_else(|| {
                std::env::temp_dir()
                    .join("vt3s-hub-self-update.txt")
                    .display()
                    .to_string()
            });
        let say = |text: String| {
            println!("{text}");
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_path)
            {
                let _ = writeln!(f, "{text}");
            }
        };
        let _ = std::fs::write(&log_path, "");
        let current = update::current_version();
        let r = match update::check_now() {
            Ok(r) => r,
            Err(e) => {
                say(format!("check-error={e}"));
                std::process::exit(2);
            }
        };
        if !update::is_newer(&r.version, &current) {
            say(format!("already latest v{current}"));
            return Ok(());
        }
        let dir = std::env::var_os("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("VT3S HUB")
            .join("updates");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("VT3S-HUB-{}-Setup.exe", r.version));
        say(format!("downloading {} -> {}", r.url, path.display()));
        if let Err(e) = update::download_to(&r, &path) {
            say(format!("download-error={e}"));
            std::process::exit(2);
        }
        say(format!("downloaded {} bytes, sha256 ok", r.size));
        if let Err(e) = update::spawn_installer(&path) {
            say(format!("install-error={e}"));
            std::process::exit(2);
        }
        say("installer started".to_string());
        return Ok(());
    }
    // 单实例：HID 状态端点只喂一个读取者，开第二个窗口会永远读不到电量。
    // --shot 是自检截图，允许在已有实例运行时单独跑。
    if !args.iter().any(|a| a == "--shot") && !single::acquire() {
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VT3S HUB")
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([1080.0, 720.0])
            // 去掉系统标题栏（连同「VT3S HUB」标题文字），改由 app.rs 自绘
            .with_decorations(false)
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


