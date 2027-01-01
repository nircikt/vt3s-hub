use crate::anim;
use crate::app::App;
use crate::macros::{self, Act, KeyDef, Macro, Step, ALPHA, DIGITS, MEDIA, MODS, PHYS, SYMBOLS};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Ui, Vec2};

pub const KEYS: [&str; 8] = PHYS;
pub const MODES: [(&str, &str); 3] = [
    ("常规", "映射到另一个鼠标按键或单个键盘键，最省事、最稳。"),
    ("组合键", "Ctrl / Shift / Alt / Win + 某个键，一次按下就是一串。"),
    ("宏定义", "按键、延迟、坐标排成序列，可录制、可循环播放。"),
];

fn key_name(vk: u16) -> String {
    for list in [&ALPHA[..], &DIGITS[..], &SYMBOLS[..], &MEDIA[..]] {
        for k in list {
            if k.vk == vk {
                return k.label.to_string();
            }
        }
    }
    format!("VK {vk:02X}")
}

fn act_text(a: &Act) -> String {
    match a {
        Act::None => "未设置".into(),
        Act::Mouse(n) => PHYS.get(*n as usize).copied().unwrap_or("鼠标键").to_string(),
        Act::Key(vk) => key_name(*vk),
        Act::Combo { mods, key } => {
            let mut s = String::new();
            for (i, (name, _)) in MODS.iter().enumerate() {
                if mods & (1 << i) != 0 {
                    s.push_str(name);
                    s.push('+');
                }
            }
            s.push_str(&key_name(*key));
            s
        }
        Act::Macro(i) => format!("宏 {}", i + 1),
    }
}

fn set_act(app: &mut App, ui: &Ui, a: Act) {
    let idx = app.remap_key;
    {
        let mut st = macros::state();
        if st.acts[idx] == a {
            st.acts[idx] = Act::None;
        } else {
            st.acts[idx] = a;
        }
    }
    macros::save();
    let txt = {
        let st = macros::state();
        format!("{} → {}", KEYS[idx], act_text(&st.acts[idx]))
    };
    app.toast(txt, ui.input(|i| i.time));
}

/// 三张字符表共用的胶囊网格；点了返回 vk
fn char_grid(ui: &mut Ui, tab: usize, prefix: &str) -> Option<KeyDef> {
    let mut hit: Option<KeyDef> = None;
    let (list, cols): (&[KeyDef], usize) = match tab {
        1 => (&MEDIA[..], 6),
        _ => (&SYMBOLS[..], 11),
    };
    if tab == 0 {
        // 基础字符：字母 + 数字
        let mut start = 0usize;
        while start < ALPHA.len() {
            let from = start;
            grid_row(ui, 13, 6.0, |c, ui, cell_w| {
                let i = from + c;
                if i >= ALPHA.len() {
                    return;
                }
                if chip(ui, &format!("{prefix}a{i}"), ALPHA[i].label, false, cell_w, 32.0) {
                    hit = Some(ALPHA[i]);
                }
            });
            start += 13;
            ui.add_space(6.0);
        }
        let mut start = 0usize;
        while start < DIGITS.len() {
            let from = start;
            grid_row(ui, 10, 6.0, |c, ui, cell_w| {
                let i = from + c;
                if i >= DIGITS.len() {
                    return;
                }
                if chip(ui, &format!("{prefix}d{i}"), DIGITS[i].label, false, cell_w, 32.0) {
                    hit = Some(DIGITS[i]);
                }
            });
            start += 10;
            ui.add_space(6.0);
        }
        return hit;
    }
    let mut start = 0usize;
    while start < list.len() {
        let from = start;
        grid_row(ui, cols, 6.0, |c, ui, cell_w| {
            let i = from + c;
            if i >= list.len() {
                return;
            }
            if chip(ui, &format!("{prefix}{i}"), list[i].label, false, cell_w, 32.0) {
                hit = Some(list[i]);
            }
        });
        start += cols;
        ui.add_space(6.0);
    }
    hit
}

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let enabled = macros::is_enabled();
    heading(
        app,
        ui,
        w,
        "button remap",
        "改键",
        "八个物理按键：常规 / 组合键 / 宏定义，按下即生效，字符表按官方 A HUB 铺开。",
        Some((
            if enabled { "软件改键已启用" } else { "软件改键已关闭" },
            if enabled { Tone::Ok } else { Tone::Neutral },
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
                ui.add_space(2.0);
                let mut on = enabled;
                switch_row(
                    ui,
                    "remap-enable",
                    "启用软件改键",
                    "命中即拦截并重发，默认关闭",
                    &mut on,
                    iw,
                );
                if on != enabled {
                    macros::start();
                    macros::set_enabled(on);
                    app.toast(
                        if on { "软件改键已启用" } else { "软件改键已关闭" },
                        ui.input(|i| i.time),
                    );
                }
                ui.add_space(6.0);
                let cur = {
                    let st = macros::state();
                    act_text(&st.acts[app.remap_key])
                };
                note(
                    ui,
                    iw,
                    &format!("{} 当前指向：{}", KEYS[app.remap_key], cur),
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
                            let cid = egui::Id::new(("mode", i));
                            let resp = ui.interact(r, cid, Sense::click());
                            if resp.hovered() {
                                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                            }
                            let on = app.remap_mode == i;
                            let hot = anim::ease_on(ui, cid.with("hot"), resp.hovered(), 0.03);
                            let p = ui.painter();
                            p.rect(
                                r,
                                round(R_XS + 2.0),
                                if on {
                                    accent_soft(24)
                                } else {
                                    anim::mix(PANEL, PANEL_RAISED, hot * 0.8)
                                },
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

    match app.remap_mode {
        0 => target_simple(app, ui, w),
        1 => target_combo(app, ui, w),
        _ => macro_editor(app, ui, w),
    }
}

// ---------------------------------------------------------------- 常规
fn target_simple(app: &mut App, ui: &mut Ui, w: f32) {
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        let cur = {
            let st = macros::state();
            act_text(&st.acts[app.remap_key])
        };
        card_head(
            ui,
            iw,
            "映射目标",
            &format!("{} → {} · 常规", KEYS[app.remap_key], cur),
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
        ui.add_space(12.0);

        // 鼠标键 + 字符表
        let mut hit_mouse: Option<u8> = None;
        tinted(ui, "鼠标键", MUTED);
        ui.add_space(6.0);
        let mut start = 0usize;
        while start < PHYS.len() {
            let from = start;
            grid_row(ui, 4, 6.0, |c, ui, cell_w| {
                let i = from + c;
                if i >= PHYS.len() {
                    return;
                }
                if chip(ui, &format!("mt{}", i), PHYS[i], false, cell_w, 32.0) {
                    hit_mouse = Some(i as u8);
                }
            });
            start += 4;
            ui.add_space(6.0);
        }
        if let Some(i) = hit_mouse {
            set_act(app, ui, Act::Mouse(i));
        }

        ui.add_space(4.0);
        match app.remap_tab {
            0 => tinted(ui, "字母", MUTED),
            1 => tinted(ui, "多媒体", MUTED),
            _ => tinted(ui, "键盘字符", MUTED),
        }
        ui.add_space(6.0);
        if let Some(k) = char_grid(ui, app.remap_tab, "rg") {
            set_act(app, ui, Act::Key(k.vk));
        }
    });
}

// ---------------------------------------------------------------- 组合键
fn target_combo(app: &mut App, ui: &mut Ui, w: f32) {
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        let cur = {
            let st = macros::state();
            act_text(&st.acts[app.remap_key])
        };
        card_head(
            ui,
            iw,
            "组合键",
            &format!("{} → {} · 组合键", KEYS[app.remap_key], cur),
        );
        ui.add_space(10.0);
        tinted(ui, "修饰键（可多选）", MUTED);
        ui.add_space(6.0);
        let mut mods = app.combo_mods;
        let mut changed = false;
        grid_row(ui, 4, 8.0, |i, ui, cell_w| {
            let on = mods & (1 << i) != 0;
            if chip(ui, &format!("mod{}", i), MODS[i].0, on, cell_w.min(120.0), 34.0) {
                mods ^= 1 << i;
                changed = true;
            }
        });
        if changed {
            app.combo_mods = mods;
        }
        ui.add_space(12.0);

        let mut pick_tab: Option<usize> = None;
        grid_row(ui, 3, 8.0, |i, ui, cell_w| {
            let tab = ["基础字符", "多媒体", "键盘字符"][i];
            if chip(ui, &format!("ctab{}", i), tab, app.remap_tab == i, cell_w.min(132.0), 30.0) {
                pick_tab = Some(i);
            }
        });
        if let Some(i) = pick_tab {
            app.remap_tab = i;
        }
        ui.add_space(12.0);

        // 预览
        let preview = {
            let mut s = String::new();
            for (i, (name, _)) in MODS.iter().enumerate() {
                if app.combo_mods & (1 << i) != 0 {
                    s.push_str(name);
                    s.push_str(" + ");
                }
            }
            if s.is_empty() {
                "（先选修饰键，再点下面的主键）".to_string()
            } else {
                s.push('…');
                s
            }
        };
        let (prect, _) = ui.allocate_exact_size(Vec2::new(iw, 40.0), Sense::hover());
        ui.painter()
            .rect_filled(prect, round(R_XS + 2.0), PANEL_RAISED);
        ui.painter().galley(
            Pos2::new(prect.min.x + 12.0, prect.center().y - 8.0),
            ui.painter().layout(preview, f_small(), TEXT, iw - 24.0),
            TEXT,
        );
        ui.add_space(12.0);
        if let Some(k) = char_grid(ui, app.remap_tab, "cg") {
            let m = app.combo_mods;
            if m == 0 {
                app.toast("先选一个修饰键", ui.input(|i| i.time));
            } else {
                set_act(app, ui, Act::Combo { mods: m, key: k.vk });
            }
        }
    });
}

// ---------------------------------------------------------------- 宏
fn step_text(s: &Step) -> String {
    match s {
        Step::Key { vk, down } => format!(
            "{} {}",
            key_name(*vk),
            if *down { "按下" } else { "抬起" }
        ),
        Step::Mouse { btn, down } => format!(
            "{} {}",
            PHYS.get(*btn as usize).copied().unwrap_or("鼠标键"),
            if *down { "按下" } else { "抬起" }
        ),
        Step::Delay(ms) => format!("延迟 {ms} 毫秒"),
        Step::Coord(x, y) => format!("坐标 X:{x} Y:{y}"),
    }
}

/// 开关 + 左侧说明文字，A HUB 宏页那种一列一个。
fn switch_cell(ui: &mut Ui, id: &str, label: &str, on: &mut bool, w: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 44.0), Sense::hover());
    let g = ui.painter().layout(label.to_owned(), f_tiny(), MUTED, w - 52.0);
    ui.painter().galley(
        Pos2::new(r.min.x, r.center().y - g.size().y * 0.5),
        g,
        MUTED,
    );
    let sr = Rect::from_min_size(
        Pos2::new(r.max.x - 44.0, r.center().y - 12.0),
        Vec2::new(44.0, 24.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(sr), |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        switch(ui, id, on);
    });
}

/// 固定矩形上的胶囊按钮，避开滚动区把布局游标顶飞的问题。
fn bar_button(ui: &mut Ui, r: Rect, id: &str, label: &str, soft: bool) -> bool {
    let rid = egui::Id::new(id);
    let resp = ui.interact(r, rid, Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
    }
    let hot = anim::ease_on(ui, rid.with("h"), resp.hovered(), 0.03);
    let p = ui.painter();
    p.rect(
        r,
        round(999.0),
        if soft {
            anim::mix(PANEL_RAISED, alpha(ACCENT, 18), hot)
        } else {
            anim::mix(Color32::WHITE, PANEL_RAISED, hot)
        },
        egui::Stroke {
            width: 1.0,
            color: anim::mix(BORDER_SOFT, alpha(ACCENT, 120), hot),
        },
    );
    p.text(
        r.center(),
        egui::Align2::CENTER_CENTER,
        label,
        f_small(),
        anim::mix(TEXT, ACCENT_STRONG, hot),
    );
    resp.clicked()
}

fn macro_list(app: &mut App, ui: &mut Ui, lw: f32, area: Rect) {
    ui.set_width(lw);
    let metas: Vec<(String, usize, u32)> = {
        let st = macros::state();
        st.macros
            .iter()
            .map(|m| (m.name.clone(), m.steps.len(), m.loops))
            .collect()
    };
    let n = metas.len();
    card_head(ui, lw, "宏列表", &format!("{n} 个"));
    ui.add_space(8.0);
    let list_h = (area.height() - 26.0 - 8.0 - 8.0 - 34.0).max(120.0);
    let (list_rect, _) = ui.allocate_exact_size(Vec2::new(lw, list_h), Sense::hover());
    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("mac-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(lw);
                for (i, (name, steps, loops)) in metas.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(Vec2::new(lw, 44.0), Sense::hover());
                let rid = egui::Id::new(("mac-pick", i));
                let resp = ui.interact(r, rid, Sense::click());
                if resp.hovered() {
                    ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    app.macro_sel = i;
                }
                let on = app.macro_sel == i;
                let hot = anim::ease_on(ui, rid.with("h"), resp.hovered(), 0.03);
                let boxr = Rect::from_min_max(
                    r.min + Vec2::new(0.0, 2.0),
                    r.max - Vec2::new(2.0, 2.0),
                );
                let p = ui.painter();
                p.rect(
                    boxr,
                    round(R_XS + 2.0),
                    if on {
                        accent_soft(26)
                    } else {
                        anim::mix(PANEL, PANEL_RAISED, hot)
                    },
                    egui::Stroke {
                        width: 1.0,
                        color: if on {
                            alpha(ACCENT, 110)
                        } else {
                            anim::mix(BORDER_SOFT, BORDER, hot)
                        },
                    },
                );
                p.text(
                    Pos2::new(boxr.min.x + 10.0, boxr.center().y - 8.0),
                    egui::Align2::LEFT_CENTER,
                    name,
                    f_small(),
                    if on { ACCENT_STRONG } else { TEXT },
                );
                p.text(
                    Pos2::new(boxr.min.x + 10.0, boxr.center().y + 11.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{steps} 步 · 循环 {loops}"),
                    f_tiny(),
                    FAINT,
                );
                    ui.add_space(6.0);
                }
            });
    });
    let bw = (lw - 8.0) * 0.5;
    let by = area.max.y - 34.0;
    let r1 = Rect::from_min_size(Pos2::new(area.min.x, by), Vec2::new(bw, 34.0));
    let r2 = Rect::from_min_size(Pos2::new(area.min.x + bw + 8.0, by), Vec2::new(bw, 34.0));
    if bar_button(ui, r1, "mac-new", "＋ 新建", true) {
        let idx = {
            let mut st = macros::state();
            let idx = st.macros.len();
            st.macros.push(Macro::new(format!("宏 {}", idx + 1)));
            idx
        };
        app.macro_sel = idx;
        macros::save();
        app.toast("已新建宏", ui.input(|i| i.time));
    }
    if bar_button(ui, r2, "mac-del", "删除", false) {
        let n = macros::state().macros.len();
        if n <= 1 {
            app.toast("至少保留一个宏", ui.input(|i| i.time));
        } else {
            let sel = app.macro_sel;
            macros::state().macros.remove(sel);
            app.macro_sel = sel.saturating_sub(1).min(n - 2);
            macros::save();
            app.toast("已删除宏", ui.input(|i| i.time));
        }
    }
}

fn macro_body(app: &mut App, ui: &mut Ui, rw: f32) {
    ui.set_width(rw);
    let sel = app.macro_sel.min(macros::state().macros.len().saturating_sub(1));
    let (name, len, loops, ignore, toggle, on_press) = {
        let st = macros::state();
        let m = &st.macros[sel];
        (
            m.name.clone(),
            m.steps.len(),
            m.loops,
            m.ignore_delay,
            m.toggle,
            m.on_press,
        )
    };
    card_head(ui, rw, "宏编辑", &format!("{name} · {len} 步"));
    ui.add_space(8.0);
    let now = ui.input(|i| i.time);
    let mut loops_new = loops;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let rec = macros::recording();
        if button(
            ui,
            "mac-rec",
            if rec { "停止录制" } else { "开始录制" },
            if rec { Btn::Primary } else { Btn::Soft },
            96.0,
        )
        .clicked()
        {
            if rec {
                let steps = macros::stop_record();
                let add = steps.len();
                for s in steps {
                    macros::push_step(sel, s);
                }
                macros::save();
                app.toast(format!("已录制 {add} 步"), now);
            } else {
                macros::start_record();
                app.toast("开始录制：按键盘或鼠标键", now);
            }
        }
        if button(ui, "mac-play", "试运行", Btn::Primary, 84.0).clicked() {
            macros::play_macro(sel);
            app.toast(format!("播放 {name}"), now);
        }
        if button(ui, "mac-stop", "停止", Btn::Ghost, 64.0).clicked() {
            macros::stop_all();
            app.toast("已停止", now);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if button(ui, "mac-lp", "＋", Btn::Soft, 28.0).clicked() {
                loops_new = (loops + 1).min(99);
            }
            tinted(ui, &format!("{loops}"), TEXT);
            if button(ui, "mac-lm", "−", Btn::Soft, 28.0).clicked() {
                loops_new = loops.saturating_sub(1).max(1);
            }
            tinted(ui, "循环次数", MUTED);
        });
    });
    if loops_new != loops {
        macros::state().macros[sel].loops = loops_new;
        macros::save();
    }
    ui.add_space(4.0);
    let mut sw = [ignore, toggle, on_press];
    grid_row(ui, 3, 10.0, |i, ui, cell_w| {
        switch_cell(
            ui,
            &format!("mac-sw{i}"),
            [
                "忽略事件之间的延迟",
                "使用指派按键切换开/关播放",
                "按下时播放",
            ][i],
            &mut sw[i],
            cell_w,
        );
    });
    if sw != [ignore, toggle, on_press] {
        {
            let mut st = macros::state();
            let m = &mut st.macros[sel];
            m.ignore_delay = sw[0];
            m.toggle = sw[1];
            m.on_press = sw[2];
        }
        macros::save();
    }
    ui.add_space(6.0);
    tinted(ui, "步骤序列", MUTED);
    ui.add_space(4.0);
    let steps: Vec<Step> = macros::state().macros[sel].steps.clone();
    let mut del: Option<usize> = None;
    let (box_rect, _) = ui.allocate_exact_size(Vec2::new(rw, 92.0), Sense::hover());
    ui.painter()
        .rect_filled(box_rect, round(R_XS + 2.0), PANEL_RAISED);
    let inner_rect = box_rect.shrink2(Vec2::new(6.0, 6.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner_rect), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("mac-steps")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(inner_rect.width());
                if steps.is_empty() {
                    tinted(
                        ui,
                        "还没有步骤：点下面的字符表，或用 ＋ 延迟 / ＋ 坐标。",
                        FAINT,
                    );
                }
                for (i, s) in steps.iter().enumerate() {
                    let (r, _) =
                        ui.allocate_exact_size(Vec2::new(inner_rect.width(), 30.0), Sense::hover());
                    let rid = egui::Id::new(("mac-step", i));
                    let dr = Rect::from_min_size(
                        Pos2::new(r.max.x - 28.0, r.center().y - 12.0),
                        Vec2::splat(24.0),
                    );
                    let resp = ui.interact(dr, rid, Sense::click());
                    if resp.hovered() {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        del = Some(i);
                    }
                    let hot = anim::ease_on(ui, rid.with("h"), resp.hovered(), 0.03);
                    let p = ui.painter();
                    p.rect(
                        r.shrink2(Vec2::new(0.0, 2.0)),
                        round(R_XS),
                        PANEL,
                        egui::Stroke::NONE,
                    );
                    p.text(
                        Pos2::new(r.min.x + 8.0, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        format!("{:02}", i + 1),
                        f_tiny(),
                        FAINT,
                    );
                    p.text(
                        Pos2::new(r.min.x + 34.0, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        step_text(s),
                        f_small(),
                        TEXT,
                    );
                    p.text(
                        dr.center(),
                        egui::Align2::CENTER_CENTER,
                        "✕",
                        f_small(),
                        anim::mix(FAINT, BAD, hot),
                    );
                    ui.add_space(4.0);
                }
            });
    });
    if let Some(i) = del {
        macros::remove_step(sel, i);
        macros::save();
    }
    ui.add_space(6.0);
    let now2 = ui.input(|i| i.time);
    let mut delay = app.macro_delay;
    let mut add_delay = false;
    let mut add_coord = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if chip(ui, "mac-add-delay", "＋ 延迟", false, 84.0, 28.0) {
            add_delay = true;
        }
        if chip(ui, "mac-add-pos", "＋ 坐标", false, 84.0, 28.0) {
            add_coord = true;
        }
        if button(ui, "mac-dm", "−", Btn::Soft, 26.0).clicked() {
            delay = delay.saturating_sub(10).max(10);
        }
        tinted(ui, &format!("{delay} ms"), TEXT);
        if button(ui, "mac-dp", "＋", Btn::Soft, 26.0).clicked() {
            delay = (delay + 10).min(5000);
        }
    });
    app.macro_delay = delay;
    if add_delay {
        macros::push_step(sel, Step::Delay(delay));
        macros::save();
        app.toast(format!("已追加延迟 {delay} ms"), now2);
    }
    if add_coord {
        let (x, y) = macros::cursor_pos();
        macros::push_step(sel, Step::Coord(x, y));
        macros::save();
        app.toast(format!("已追加坐标 {x},{y}"), now2);
    }
    let _ = now;
}

fn macro_editor(app: &mut App, ui: &mut Ui, w: f32) {
    if macros::state().macros.is_empty() {
        macros::state().macros.push(Macro::new("宏 1"));
    }
    let n = macros::state().macros.len();
    if app.macro_sel >= n {
        app.macro_sel = n - 1;
    }
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        let (block, _) = ui.allocate_exact_size(Vec2::new(iw, 300.0), Sense::hover());
        let lw = (iw * 0.26).clamp(210.0, 260.0);
        let left = Rect::from_min_size(block.min, Vec2::new(lw, block.height()));
        let right = Rect::from_min_size(
            Pos2::new(block.min.x + lw + GAP, block.min.y),
            Vec2::new(iw - lw - GAP, block.height()),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(left), |ui| {
            macro_list(app, ui, lw, left);
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
            macro_body(app, ui, right.width());
        });
    });

    ui.add_space(GAP);
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        let sel = app.macro_sel;
        card_head(
            ui,
            iw,
            "插入按键",
            "点一下：按下 → 30 毫秒 → 抬起 追加到当前宏",
        );
        ui.add_space(10.0);
        let mut tab = app.remap_tab;
        grid_row(ui, 3, 8.0, |i, ui, cell_w| {
            if chip(
                ui,
                &format!("mtab{i}"),
                ["基础字符", "多媒体", "键盘字符"][i],
                tab == i,
                cell_w.min(132.0),
                30.0,
            ) {
                tab = i;
            }
        });
        app.remap_tab = tab;
        ui.add_space(10.0);
        if let Some(k) = char_grid(ui, tab, "mg") {
            let hold = if matches!(k.vk, 0x10..=0x12 | 0x5B) {
                600
            } else {
                30
            };
            macros::push_step(
                sel,
                Step::Key {
                    vk: k.vk,
                    down: true,
                },
            );
            macros::push_step(sel, Step::Delay(hold));
            macros::push_step(
                sel,
                Step::Key {
                    vk: k.vk,
                    down: false,
                },
            );
            macros::save();
            app.toast(format!("已追加 {}", k.label), ui.input(|i| i.time));
        }
    });
}

