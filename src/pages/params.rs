use crate::app::App;
use crate::model::{code_from_lod_mm, lod_mm};
use crate::pages::*;
use crate::sys;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{Align, Id, Layout, Ui};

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
    ui.add_space(16.0);

    cols2_auto(
        ui,
        app,
        w,
        GAP,
        0.5,
        |app, ui, cw| {
            let iw = inner(cw);
            // ---------- Windows 指针速度
            card_auto(ui, cw, |ui| {
                card_head(ui, iw, "Windows 指针速度", "系统设置 · 立即生效");
                ui.add_space(16.0);
                let mut v = app.system_speed;
                // Windows 指针速度用与静默高度完全相同的滑轨交互（滑块 + −/+ + 端点）
                slider(ui, "sysspeed", &mut v, 1.0, 20.0, 1.0, iw);
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    tinted(ui, "指针速度", MUTED);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        tinted(ui, &format!("{:.0} / 20", v), TEXT);
                    });
                });
                if v != app.system_speed {
                    app.system_speed = v;
                    let ok = sys::set_mouse_speed(v as u32);
                    let now = ui.input(|i| i.time);
                    if ok {
                        app.toast(format!("系统指针速度已设为 {:.0}", v), now);
                    }
                }
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    tinted(ui, "1", FAINT);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        tinted(ui, "20", FAINT);
                    });
                });
                ui.add_space(18.0);
                let mut accel_off = app.accel_off;
                switch_row(
                    ui,
                    "noaccel",
                    "关闭指针加速",
                    "让 DPI 成为唯一变量（写入 SPI_SETMOUSE 的加速参数）",
                    &mut accel_off,
                    iw,
                );
                if accel_off != app.accel_off {
                    app.accel_off = accel_off;
                    let now = ui.input(|i| i.time);
                    if sys::disable_pointer_accel(accel_off) {
                        app.toast(
                            if accel_off {
                                "已关闭 Windows 指针加速"
                            } else {
                                "已恢复 Windows 指针加速"
                            },
                            now,
                        );
                    } else {
                        app.toast("写入系统指针加速设置失败", now);
                    }
                }
                ui.add_space(16.0);
                note(
                    ui,
                    iw,
                    "这一项改的是 Windows 系统设置，不写鼠标板载，重装系统后需要重设。",
                );
            });
            ui.add_space(GAP);

            // ---------- 传感器角度
            card_auto(ui, cw, |ui| {
                card_head(ui, iw, "传感器角度", "寄存器 0xC4");
                ui.add_space(10.0);
                let mut ang = app.edit.sensor_angle;
                angle_dial(
                    ui,
                    Id::new("angle_dial"),
                    &mut ang,
                    -30,
                    30,
                    iw,
                );
                if ang != app.edit.sensor_angle {
                    app.edit.sensor_angle = ang;
                    app.mark_dirty();
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button(ui, "angle_reset", "复位到 0°", Btn::Ghost, 112.0).clicked()
                        && app.edit.sensor_angle != 0
                    {
                        app.edit.sensor_angle = 0;
                        app.mark_dirty();
                    }
                    tinted(ui, "左右按钮每次 ±1°", FAINT);
                });
                ui.add_space(18.0);
                para(
                    ui,
                    "不是 UI 装饰：0xC4 是协议里真实存在的角度参数，写入后鼠标的光学坐标系整体旋转，用来补偿握持偏斜。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
            });
        },
        |app, ui, cw| {
            let iw = inner(cw);
            // ---------- 静默高度 + 玻璃 + 运动同步
            card_auto(ui, cw, |ui| {
                card_head(ui, iw, "静默高度 LOD", "寄存器 0x84");
                ui.add_space(16.0);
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
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    tinted(ui, "1.0 mm", FAINT);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        tinted(ui, "2.0 mm", FAINT);
                    });
                });
                ui.add_space(10.0);
                tinted(
                    ui,
                    &format!("写入值 0x{:02X}（1.0~2.0 mm，步进 0.1）", app.edit.lod_code),
                    FAINT,
                );
                ui.add_space(18.0);
                switch_row(
                    ui,
                    "glass",
                    "玻璃追踪模式",
                    "在玻璃/镜面桌面上提高表面追踪灵敏度，普通布垫不必开",
                    &mut app.edit.glass_mode,
                    iw,
                );
                ui.add_space(10.0);
                switch_row(
                    ui,
                    "msync",
                    "运动同步",
                    "Motion Sync：按回报率节拍对齐传感器采样，波形更整齐",
                    &mut app.edit.motion_sync,
                    iw,
                );
            });
            ui.add_space(GAP);

            // ---------- 轨迹修正
            card_auto(ui, cw, |ui| {
                card_head(ui, iw, "轨迹修正", "寄存器 0xC3");
                ui.add_space(16.0);
                switch_row(
                    ui,
                    "linear",
                    "直线修正",
                    "把斜向划动拉成直线 —— 画图神器，打游戏会抹掉手部曲线",
                    &mut app.edit.linear_correction,
                    iw,
                );
                ui.add_space(10.0);
                switch_row(
                    ui,
                    "ripple",
                    "波纹抑制",
                    "滤掉高频抖动，代价是轻微延迟",
                    &mut app.edit.ripple_correction,
                    iw,
                );
                ui.add_space(16.0);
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

