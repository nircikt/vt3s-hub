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

/// 基础字符：26 个字母
pub const ALPHA: [&str; 26] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S",
    "T", "U", "V", "W", "X", "Y", "Z",
];
/// 数字
pub const DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
/// 多媒体键（HID Consumer 标准页，与 A HUB 列表一致）
pub const MEDIA: [&str; 18] = [
    "播放 / 暂停",
    "停止",
    "上一曲",
    "下一曲",
    "音量 +",
    "音量 -",
    "静音",
    "麦克风静音",
    "浏览器主页",
    "搜索",
    "收藏夹",
    "刷新",
    "上一页",
    "下一页",
    "计算器",
    "邮件",
    "我的电脑",
    "播放器",
];
/// 键盘字符（HID Keyboard 标准页）
pub const SYMBOLS: [&str; 62] = [
    "Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "PrtSc",
    "Scroll", "Pause", "`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "Back",
    "Tab", "[", "]", "\\", "Caps", ";", "'", "Enter", "Shift", ",", ".", "/", "Ctrl", "Win", "Alt",
    "Space", "Menu", "Ins", "Home", "PgUp", "Del", "End", "PgDn", "←", "↑", "→", "↓", "Num", "/",
    "*", "-", "+",
];

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "button remap",
        "改键",
        "八个物理按键的映射：常规 / 组合键 / 宏定义，字符表按官方 A HUB 铺开。",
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
                note(ui, iw, "选中按键后，在下面挑一个目标按键 / 字符。");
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
                        card_head(
                            ui,
                            iw,
                            "键位示意",
                            &format!("当前选中：{}", KEYS[app.remap_key]),
                        );
                        ui.add_space(8.0);
                        let (area, _) =
                            ui.allocate_exact_size(Vec2::new(iw, 250.0), Sense::hover());
                        mouse_art(ui.painter(), area, ACCENT, app.remap_key);
                    });
                },
                |app, ui, rw| {
                    card_auto(ui, rw, |ui| {
                        let iw = inner(rw);
                        card_head(ui, iw, "映射模式", "");
                        ui.add_space(10.0);
                        for (i, (name, desc)) in MODES.iter().enumerate() {
                            let dg = ui
                                .painter()
                                .layout(desc.to_string(), f_tiny(), FAINT, iw - 24.0);
                            let rh = 26.0 + dg.size().y + 10.0;
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::new(iw, rh), Sense::hover());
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
        let right = match app.remap_pick.as_str() {
            "" => format!("当前：{} · {}", KEYS[app.remap_key], MODES[app.remap_mode].0),
            pick => format!(
                "{} → {} · {}",
                KEYS[app.remap_key],
                pick,
                MODES[app.remap_mode].0
            ),
        };
        card_head(ui, iw, "映射目标", &right);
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
        ui.add_space(12.0);

        let picked: Option<&'static str>;
        match app.remap_tab {
            0 => {
                let mut pick_alpha: Option<&'static str> = None;
                let mut pick_digit: Option<&'static str> = None;
                tinted(ui, "字母", MUTED);
                ui.add_space(6.0);
                chips_grid(ui, &ALPHA, 13, "ra", &mut pick_alpha);
                ui.add_space(4.0);
                tinted(ui, "数字", MUTED);
                ui.add_space(6.0);
                chips_grid(ui, &DIGITS, 10, "rd", &mut pick_digit);
                picked = pick_alpha.or(pick_digit);
            }
            1 => {
                let mut pick_media: Option<&'static str> = None;
                chips_grid(ui, &MEDIA, 6, "rm", &mut pick_media);
                picked = pick_media;
            }
            _ => {
                let mut pick_sym: Option<&'static str> = None;
                chips_grid(ui, &SYMBOLS, 11, "rs", &mut pick_sym);
                picked = pick_sym;
            }
        }
        if let Some(lab) = picked {
            app.remap_pick = lab.to_string();
            let now = ui.input(|i| i.time);
            let msg = format!("{} → {}", KEYS[app.remap_key], lab);
            app.toast(msg, now);
        }
    });
}

/// 均分网格铺一串字符胶囊
fn chips_grid(
    ui: &mut Ui,
    list: &'static [&'static str],
    cols: usize,
    id_prefix: &str,
    picked: &mut Option<&'static str>,
) {
    let mut start = 0usize;
    while start < list.len() {
        let mut batch: Option<&'static str> = None;
        let from = start;
        grid_row(ui, cols, 6.0, |c, ui, cell_w| {
            let idx = from + c;
            if idx >= list.len() {
                return;
            }
            let lab = list[idx];
            if chip(
                ui,
                &format!("{}{}", id_prefix, idx),
                lab,
                false,
                cell_w,
                32.0,
            ) {
                batch = Some(lab);
            }
        });
        if batch.is_some() {
            *picked = batch;
        }
        start += cols;
        ui.add_space(6.0);
    }
}
