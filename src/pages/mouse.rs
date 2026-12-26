use crate::app::App;
use crate::link::Job;
use crate::model::preset_official;
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{Ui, Vec2};

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "device settings",
        "鼠标设置",
        "休眠、低电量提示、无线策略、通讯协议与配置组切换。",
        Some((
            if connected { "板载已连接" } else { "未连接" },
            if connected { Tone::Ok } else { Tone::Bad },
        )),
    );
    ui.add_space(14.0);

    let h = 214.0;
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
                card_head(ui, iw, "无线休眠", "寄存器 0xC2");
                ui.add_space(4.0);
                let options: [(&str, u8); 6] = [
                    ("2 分钟", 2),
                    ("5 分钟", 5),
                    ("10 分钟", 10),
                    ("30 分钟", 30),
                    ("60 分钟", 60),
                    ("永不", 0xFF),
                ];
                let cw3 = ((iw - 16.0) / 3.0).floor();
                for row in 0..2 {
                    ui.horizontal(|ui| {
                        for c in 0..3 {
                            let idx = row * 3 + c;
                            let (label, value) = options[idx];
                            let selected = app.edit.sleep_minutes == value;
                            if chip(
                                ui,
                                &format!("sleep{}", idx),
                                label,
                                selected,
                                cw3,
                                36.0,
                            ) {
                                app.edit.sleep_minutes = value;
                                app.mark_dirty();
                            }
                            ui.add_space(8.0);
                        }
                    });
                    ui.add_space(8.0);
                }
                ui.add_space(2.0);
                para(
                    ui,
                    "2.4G 下休眠越短越省电，但唤醒有几十毫秒的迟滞；打游戏建议 30 分钟以上或永不。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
            });
        },
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "无线与提示", "寄存器 0xD8 / 0xD9");
                ui.add_space(6.0);
                switch_row(
                    ui,
                    "lowbat",
                    "低电量 LED 提示",
                    "电量低于 20% 时鼠标本体指示灯闪烁",
                    &mut app.edit.low_battery_warn,
                    iw,
                );
                ui.add_space(8.0);
                let mut sel = if app.edit.rf_strength == 1 { 1 } else { 0 };
                tinted(ui, "射频策略", MUTED);
                ui.add_space(4.0);
                if segmented(
                    ui,
                    "rf",
                    &["智能调节", "满格射频"],
                    &mut sel,
                    (iw * 0.8).min(320.0),
                ) {
                    app.edit.rf_strength = if sel == 1 { 1 } else { 0 };
                    app.mark_dirty();
                }
                ui.add_space(6.0);
                para(
                    ui,
                    "智能调节会在信号好时降功率省电；满格射频换来更稳的 2000Hz 以上回报率。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
            });
        },
    );
    ui.add_space(GAP);

    let h2 = 214.0;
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
                card_head(ui, iw, "通讯协议", "全局寄存器 0x00:0x60");
                ui.add_space(6.0);
                let mut sel = if app.edit.rf_protocol == 2 { 1 } else { 0 };
                if segmented(
                    ui,
                    "proto",
                    &["高效 turbo", "初始协议"],
                    &mut sel,
                    (iw * 0.9).min(360.0),
                ) {
                    app.edit.rf_protocol = if sel == 1 { 2 } else { 0 };
                    app.mark_dirty();
                }
                ui.add_space(10.0);
                para(
                    ui,
                    "高效 turbo 是出厂默认的高回报率链路；切到初始协议相当于兼容模式，回报率上限会掉到 1000Hz。这个寄存器不属于配置组，三组共用同一个值。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
            });
        },
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h2), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "配置组", "0x01:0x0C");
                ui.add_space(6.0);
                para(
                    ui,
                    "鼠标板载可以存 3 组完整配置，切换是写组指针寄存器（立即生效，不需要重启）。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    for g in 0..3 {
                        let active = app.edit.active_group == g;
                        if chip(
                            ui,
                            &format!("group{}", g),
                            &format!("第 {} 组", g + 1),
                            active,
                            92.0,
                            34.0,
                        ) && connected
                        {
                            app.link.send(Job::SwitchGroup(g));
                            app.edit.active_group = g;
                            app.mark_dirty();
                        }
                        ui.add_space(6.0);
                    }
                });
                ui.add_space(12.0);
                rule(ui, iw);
                if button(ui, "factory", "恢复官方默认参数", Btn::Ghost, 176.0).clicked() {
                    app.edit = preset_official();
                    app.dpi_sel = app.edit.active_index;
                    app.mark_dirty();
                    let now = ui.input(|i| i.time);
                    app.toast("已载入官方默认参数，确认后点顶栏应用到鼠标", now);
                }
            });
        },
    );
}
