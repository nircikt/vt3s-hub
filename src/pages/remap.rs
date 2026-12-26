use crate::app::App;
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Pos2, Sense, Ui, Vec2};

pub const KEYS: [&str; 8] = [
    "左键", "右键", "中键", "滚轮上", "滚轮下", "前进", "后退", "DPI 键",
];
pub const MODES: [(&str, &str); 3] = [
    ("常规", "映射到另一个鼠标按键，最省事、最稳。"),
    ("组合键", "映射到 Ctrl/Shift/Alt + 某个键，适合侧键改技能。"),
    ("宏定义", "一串按键序列，需要固件支持宏表（当前固件未验证）。"),
];
pub const CHARS: [&str; 19] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S",
];

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "button remap",
        "改键",
        "八个物理按键的映射关系。选择只记在界面：映射表的写入路径尚未在真机验证。",
        Some((
            if connected { "板载已连接" } else { "未连接" },
            if connected { Tone::Ok } else { Tone::Bad },
        )),
    );
    ui.add_space(14.0);

    cols2_auto(
        ui,
        app,
        w,
        GAP,
        0.30,
        |app, ui, cw| {
            card_auto(ui, cw, |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "按键", "8 个物理键");
                ui.add_space(10.0);
                for row in 0..(KEYS.len() + 1) / 2 {
                    let base_idx = row * 2;
                    let mut picked: Option<usize> = None;
                    grid_row(ui, 2, 8.0, |c, ui, cell_w| {
                        let j = base_idx + c;
                        if j >= KEYS.len() {
                            return;
                        }
                        if chip(ui, &format!("key{}", j), KEYS[j], app.remap_key == j, cell_w, 38.0)
                        {
                            picked = Some(j);
                        }
                    });
                    if let Some(j) = picked {
                        app.remap_key = j;
                    }
                    ui.add_space(8.0);
                }
                ui.add_space(4.0);
                note(
                    ui,
                    iw,
                    "映射写入寄存器尚未确认：下面的选择只影响界面预览，不会写板载。",
                );
            });
        },
        |app, ui, cw| {
            cols2_auto(
                ui,
                app,
                cw,
                GAP,
                0.46,
                |app, ui, hw| {
                    card_auto(ui, hw, |ui| {
                        let iw = inner(hw);
                        card_head(ui, iw, "键位示意", "");
                        ui.add_space(10.0);
                        let (area, _) =
                            ui.allocate_exact_size(Vec2::new(iw, 248.0), Sense::hover());
                        mouse_outline(ui.painter(), area, ACCENT, Vec2::ZERO);
                        let label = format!("当前选中：{}", KEYS[app.remap_key]);
                        centered_text(ui, area, &label, f_tiny(), MUTED);
                    });
                },
                |app, ui, rw| {
                    card_auto(ui, rw, |ui| {
                        let iw = inner(rw);
                        card_head(ui, iw, "映射模式", "");
                        ui.add_space(10.0);
                        for (i, (name, desc)) in MODES.iter().enumerate() {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(iw, 44.0), Sense::hover());
                            let resp = ui.interact(r, egui::Id::new(("mode", i)), Sense::click());
                            if resp.hovered() {
                                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                            }
                            let p = ui.painter();
                            let on = app.remap_mode == i;
                            p.rect(
                                r,
                                round(R_XS + 2.0),
                                if on { accent_soft(24) } else { PANEL },
                                egui::Stroke {
                                    width: 1.0,
                                    color: if on { alpha(ACCENT, 110) } else { BORDER_SOFT },
                                },
                            );
                            let g = p.layout(
                                name.to_string(),
                                f_small(),
                                if on { ACCENT_STRONG } else { TEXT },
                                f32::INFINITY,
                            );
                            p.galley(Pos2::new(r.min.x + 12.0, r.min.y + 6.0), g, TEXT);
                            let dg = p.layout(desc.to_string(), f_tiny(), FAINT, iw - 24.0);
                            p.galley(Pos2::new(r.min.x + 12.0, r.min.y + 24.0), dg, FAINT);
                            if resp.clicked() {
                                app.remap_mode = i;
                            }
                            ui.add_space(8.0);
                        }
                    });
                },
            );
        },
    );
    ui.add_space(GAP);

    // ---------- 映射目标
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        card_head(
            ui,
            iw,
            "映射目标",
            &format!("当前：{} · {}", KEYS[app.remap_key], MODES[app.remap_mode].0),
        );
        ui.add_space(10.0);
        let mut pick_tab: Option<usize> = None;
        grid_row(ui, 3, 8.0, |i, ui, cell_w| {
            let tab = ["基础字符", "多媒体", "键盘字符"][i];
            if chip(ui, &format!("rtab{}", i), tab, app.remap_tab == i, cell_w.min(132.0), 30.0) {
                pick_tab = Some(i);
            }
        });
        if let Some(i) = pick_tab {
            app.remap_tab = i;
        }
        ui.add_space(10.0);
        if app.remap_tab == 0 {
            for row in 0..2 {
                let base_idx = row * 10;
                let mut picked: Option<usize> = None;
                grid_row(ui, 10, 10.0, |c, ui, cell_w| {
                    let idx = base_idx + c;
                    if idx >= CHARS.len() {
                        return;
                    }
                    if chip(ui, &format!("ch{}", idx), CHARS[idx], false, cell_w, 40.0) {
                        picked = Some(idx);
                    }
                });
                if let Some(idx) = picked {
                    let now = ui.input(|i| i.time);
                    let msg = format!(
                        "{} → {}（仅界面预览，未写板载）",
                        KEYS[app.remap_key], CHARS[idx]
                    );
                    app.toast(msg, now);
                }
                ui.add_space(8.0);
            }
        } else {
            note(
                ui,
                iw,
                "该分组的字符表尚未从固件里解出（A HUB 用独立的多媒体/键盘映射表），所以这里留空而不是编造。",
            );
        }
    });
}
