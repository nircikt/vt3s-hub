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
        "系统指针速度、静默高度、传感器角度、按键防抖与轨迹修正 —— 手感的细枝末节都在这一页。",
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
                // 与静默高度完全同款的滑轨：标签行带 −/+ 微调，下方是整条滑轨与端点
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
                    sys::set_mouse_speed(v as u32);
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
                card_head(ui, iw, "传感器角度", "±30° · 板载生效");
                ui.add_space(10.0);
                let mut ang = app.edit.sensor_angle_x10;
                angle_dial(
                    ui,
                    Id::new("angle_dial"),
                    &mut ang,
                    -300,
                    300,
                    iw,
                );
                if ang != app.edit.sensor_angle_x10 {
                    app.edit.sensor_angle_x10 = ang;
                    app.mark_dirty();
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button(ui, "angle_reset", "复位到 0°", Btn::Ghost, 112.0).clicked()
                        && app.edit.sensor_angle_x10 != 0
                    {
                        app.edit.sensor_angle_x10 = 0;
                        app.mark_dirty();
                    }
                    tinted(ui, "左右按钮每次 ±0.1° · 点数字可直接输入", FAINT);
                });
                ui.add_space(18.0);
                para(
                    ui,
                    "不是 UI 装饰：角度是协议里真实存在的参数，写入后鼠标的光学坐标系整体旋转，用来补偿握持偏斜。固件按整度存，0.1° 是微调精度，写入时四舍五入到最近的整度。",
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
                card_head(ui, iw, "静默高度 LOD", "0.1 ~ 2 mm 档位");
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
                tinted(ui, "按 0.1 mm 步进，越高越早停止追踪", FAINT);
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

            // ---------- 按键防抖延迟（按下去抖 + 抬起去抖，同一张卡两个页签）
            card_auto(ui, cw, |ui| {
                card_head(ui, iw, "按键防抖延迟(ms)", "按下去抖 / 抬起去抖");
                ui.add_space(2.0);
                para(
                    ui,
                    "按下去抖过滤触点抖动造成的连击；抬起去抖决定松手后多久判定为真的抬起。两项都在同一页，改完一起写入。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(12.0);
                let tabs = ["按下去抖延迟", "抬起去抖延迟"];
                let mut tab = app.debounce_tab.min(1);
                if segmented(ui, "debtab", &tabs, &mut tab, 300.0) {
                    app.debounce_tab = tab;
                }
                ui.add_space(12.0);

                let mut v = if tab == 0 {
                    app.edit.debounce_raw as f32
                } else {
                    app.edit.lift_delay_raw as f32
                };
                let ticks: Vec<f32> = (0..=32).map(|i| i as f32).collect();
                band_slider(ui, "debval", &mut v, 0.0, 32.0, 1.0, &ticks, iw, false);
                if tab == 0 {
                    if v as u8 != app.edit.debounce_raw {
                        app.edit.debounce_raw = v as u8;
                        app.mark_dirty();
                    }
                } else if v as u8 != app.edit.lift_delay_raw {
                    app.edit.lift_delay_raw = v as u8;
                    app.mark_dirty();
                }

                ui.add_space(4.0);
                if tab == 0 {
                    if app.edit.debounce_raw <= 2 {
                        tinted(ui, "低防抖会带来自动触发（双击）风险", BAD);
                    } else {
                        tinted(ui, "官方默认 4 ms，越接近 0 越跟手", FAINT);
                    }
                } else if app.edit.lift_delay_raw <= 1 {
                    tinted(ui, "抬起判定过快，甩枪时容易出现断点", WARN);
                } else {
                    tinted(ui, "官方默认 2 ms，越大越稳但抬手判定更迟", FAINT);
                }

                ui.add_space(6.0);
                note(
                    ui,
                    iw,
                    "按键防抖与抬起延迟都存在板载配置里，和回报率、扫描率一起写入，改动即时生效。",
                );
            });
            ui.add_space(GAP);

            // ---------- 轨迹修正
            card_auto(ui, cw, |ui| {
                card_head(ui, iw, "轨迹修正", "直线 / 波纹 修正");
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
                tinted(ui, "两项全开最平滑，全关最原始", FAINT);
            });
        },
    );
}


