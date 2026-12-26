use crate::app::App;
use crate::model::{code_from_lod_mm, lod_mm};
use crate::pages::*;
use crate::sys;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{Ui, Vec2};

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "tuning",
        "参数",
        "系统指针速度、静默高度、传感器角度与轨迹修正 —— 手感的细枝末节都在这一页。",
        Some((
            if connected { "板载已连接" } else { "未连接" },
            if connected { Tone::Ok } else { Tone::Bad },
        )),
    );
    ui.add_space(14.0);

    let h = 236.0;
    cols2(
        ui,
        app,
        w,
        GAP,
        h,
        0.5,
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "Windows 指针速度", "系统设置 · 立即生效");
                ui.add_space(6.0);
                let mut v = app.system_speed;
                slider_row(
                    ui,
                    "sysspeed",
                    "指针速度",
                    &mut v,
                    1.0,
                    20.0,
                    1.0,
                    iw,
                    |x| format!("{:.0} / 20", x),
                );
                if v != app.system_speed {
                    app.system_speed = v;
                    let ok = sys::set_mouse_speed(v as u32);
                    let now = ui.input(|i| i.time);
                    if ok {
                        app.toast(format!("系统指针速度已设为 {:.0}", v), now);
                    }
                }
                ui.add_space(8.0);
                #[allow(unused_assignments)]
                let mut accel_off = false;
                switch_row(
                    ui,
                    "noaccel",
                    "关闭指针加速",
                    "让 DPI 成为唯一变量（写入 SPI_SETMOUSE 的加速参数）",
                    &mut accel_off,
                    iw,
                );
                if accel_off {
                    sys::disable_pointer_accel(true);
                }
                ui.add_space(8.0);
                note(
                    ui,
                    iw,
                    "这一项改的是 Windows 系统设置，不写鼠标板载，重装系统后需要重设。",
                );
            });
        },
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "静默高度 LOD", "寄存器 0x84");
                ui.add_space(6.0);
                let mut mm = lod_mm(app.edit.lod_code);
                slider_row(
                    ui,
                    "lod",
                    "抬起高度",
                    &mut mm,
                    1.0,
                    2.0,
                    0.1,
                    iw,
                    |x| format!("{:.1} mm", x),
                );
                let code = code_from_lod_mm(mm);
                if code != app.edit.lod_code {
                    app.edit.lod_code = code;
                    app.mark_dirty();
                }
                ui.add_space(6.0);
                tinted(ui, &format!("写入值 0x{:02X}（1.0~2.0 mm，步进 0.1）", app.edit.lod_code), FAINT);
                ui.add_space(12.0);
                switch_row(
                    ui,
                    "glass",
                    "玻璃追踪模式",
                    "在玻璃/镜面桌面上提高表面追踪灵敏度，普通布垫不必开",
                    &mut app.edit.glass_mode,
                    iw,
                );
            });
        },
    );
    ui.add_space(GAP);

    let h2 = 250.0;
    cols2(
        ui,
        app,
        w,
        GAP,
        h2,
        0.5,
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h2), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "传感器角度", "寄存器 0xC4");
                ui.add_space(6.0);
                let mut ang = app.edit.sensor_angle as f32;
                slider_row(
                    ui,
                    "angle",
                    "旋转角",
                    &mut ang,
                    -128.0,
                    127.0,
                    1.0,
                    iw,
                    |x| format!("{:.0}°", x),
                );
                if ang as i32 != app.edit.sensor_angle {
                    app.edit.sensor_angle = ang as i32;
                    app.mark_dirty();
                }
                ui.add_space(6.0);
                para(
                    ui,
                    "不是 UI 装饰：0xC4 是协议里真实存在的角度参数，写入后鼠标的光学坐标系整体旋转，用来补偿握持偏斜。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(8.0);
                // 角度小示意
                let (area, _) = ui.allocate_exact_size(Vec2::new(iw, 74.0), egui::Sense::hover());
                let c = area.center();
                let p = ui.painter();
                p.line_segment(
                    [
                        egui::Pos2::new(c.x - 60.0, c.y + 20.0),
                        egui::Pos2::new(c.x + 60.0, c.y + 20.0),
                    ],
                    egui::Stroke {
                        width: 1.0,
                        color: BORDER,
                    },
                );
                let rad = (app.edit.sensor_angle as f32).to_radians();
                let tip = egui::Pos2::new(
                    c.x - 60.0 + 120.0 * rad.cos(),
                    c.y + 20.0 - 120.0 * rad.sin() * 0.5,
                );
                p.line_segment(
                    [egui::Pos2::new(c.x - 60.0, c.y + 20.0), tip],
                    egui::Stroke {
                        width: 1.8,
                        color: ACCENT,
                    },
                );
            });
        },
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h2), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "轨迹修正", "寄存器 0xC3 / 0xC1");
                ui.add_space(8.0);
                switch_row(
                    ui,
                    "linear",
                    "直线修正",
                    "把斜向划动拉成直线 —— 画图神器，打游戏会抹掉手部曲线",
                    &mut app.edit.linear_correction,
                    iw,
                );
                switch_row(
                    ui,
                    "ripple",
                    "波纹抑制",
                    "滤掉高频抖动，代价是轻微延迟",
                    &mut app.edit.ripple_correction,
                    iw,
                );
                ui.add_space(6.0);
                let mut lift = app.edit.lift_delay_raw as f32;
                slider_row(
                    ui,
                    "lift",
                    "抬起延迟",
                    &mut lift,
                    0.0,
                    20.0,
                    1.0,
                    iw,
                    |x| format!("{:.0}", x),
                );
                if lift as u8 != app.edit.lift_delay_raw {
                    app.edit.lift_delay_raw = lift as u8;
                    app.mark_dirty();
                }
                ui.add_space(4.0);
                tinted(
                    ui,
                    &format!(
                        "修正位组合写入值 0x{:02X}（bit=1 表示关闭）",
                        (if app.edit.linear_correction { 0 } else { 1 })
                            | (if app.edit.ripple_correction { 0 } else { 2 })
                    ),
                    FAINT,
                );
            });
        },
    );
}
