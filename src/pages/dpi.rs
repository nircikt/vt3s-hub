use crate::anim as anim;
use crate::app::App;
use crate::model::{DpiSlot, MAX_DPI, MAX_SLOTS, MIN_DPI};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Id, Layout, Pos2, Rect, Sense, Ui, Vec2};

/// 官方 A HUB 的刻度：400 → 6400
const TICKS: [f32; 7] = [400.0, 800.0, 1200.0, 1600.0, 2400.0, 3200.0, 6400.0];

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "sensitivity",
        "DPI 设置",
        "档位数量、单档双轴数值与当前生效档位，全部写入板载配置。",
        Some((
            if connected { "板载已连接" } else { "未连接" },
            if connected { Tone::Ok } else { Tone::Bad },
        )),
    );
    ui.add_space(14.0);

    if app.edit.slots.is_empty() {
        app.edit.slots.push(DpiSlot::default());
    }
    if app.dpi_sel >= app.edit.slots.len() {
        app.dpi_sel = app.edit.slots.len() - 1;
    }
    let sel = app.dpi_sel;
    let indep = app.dpi_independent;
    cols2_auto(
        ui,
        app,
        w,
        GAP,
        0.27,
        |app, ui, cw| slot_card(app, ui, cw),
        |app, ui, cw| edit_card(app, ui, cw, sel, indep),
    );

    ui.add_space(GAP);

    // ---------- 档位总表
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        card_head(ui, iw, "档位表", "官方 6 档 · 双轴独立");
        ui.add_space(8.0);
        let mut text = String::new();
        for (i, slot) in app.edit.slots.iter().enumerate() {
            text.push_str(&format!(
                "档 {}{}    {} × {} counts{}      ",
                i + 1,
                if i == app.edit.active_index { "*" } else { " " },
                slot.x,
                slot.y,
                if i == app.edit.active_index { "（生效）" } else { "" }
            ));
        }
        para(ui, &text, f_small(), MUTED, iw);
        ui.add_space(6.0);
        note(
            ui,
            iw,
            "写入顺序固定为：DPI 表 X → DPI 表 Y → 档位数 → 当前档位。每一笔写完都会回读校验，任一项不一致立即停止。",
        );
    });
}

/// 左卡：DPI 档位列表（点一下切到该档编辑，绿点＝当前生效档）
fn slot_card(app: &mut App, ui: &mut Ui, cw: f32) {
    card_auto(ui, cw, |ui| {
        let iw = inner(cw);
        card_head(
            ui,
            iw,
            "DPI 档位",
            &format!("{} / {}", app.edit.slots.len(), MAX_SLOTS),
        );
        ui.add_space(14.0);
        let pill_h = 40.0;
        let n = app.edit.slots.len();
        let mut i = 0usize;
        while i < n {
            let base_idx = i;
            let mut picked: Option<usize> = None;
            grid_row(ui, 2, 8.0, |k, ui, cell_w| {
                let idx = base_idx + k;
                if idx >= n {
                    return;
                }
                let val = app.edit.slots[idx].x;
                let is_sel = idx == app.dpi_sel;
                let is_active = idx == app.edit.active_index;
                let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w, pill_h), Sense::hover());
                let resp = ui.interact(rect, Id::new(("dpipill", idx)), Sense::click());
                if resp.hovered() {
                    ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                }
                let hov = anim::ease_on(ui, resp.id.with("hov"), resp.hovered(), 0.03);
                let p = ui.painter();
                let (bg, fg) = if is_sel {
                    (ACCENT_SOFT, ACCENT_STRONG)
                } else {
                    (
                        anim::mix(PANEL, PANEL_RAISED, hov),
                        anim::mix(MUTED, TEXT, hov),
                    )
                };
                p.rect(
                    rect,
                    round(R_SM),
                    bg,
                    egui::Stroke {
                        width: 1.0,
                        color: if is_sel {
                            alpha(ACCENT, 90)
                        } else {
                            BORDER_SOFT
                        },
                    },
                );
                let g = p.layout(
                    val.to_string(),
                    egui::FontId::proportional(14.5),
                    fg,
                    f32::INFINITY,
                );
                p.galley(
                    Pos2::new(
                        rect.center().x - g.size().x * 0.5,
                        rect.center().y - g.size().y * 0.5,
                    ),
                    g,
                    fg,
                );
                if is_active {
                    p.circle_filled(Pos2::new(rect.max.x - 9.0, rect.min.y + 9.0), 2.5, OK);
                }
                if resp.clicked() {
                    picked = Some(idx);
                }
            });
            if let Some(idx) = picked {
                app.dpi_sel = idx;
            }
            ui.add_space(8.0);
            i += 2;
        }

        ui.add_space(6.0);
        let can_add = app.edit.slots.len() < MAX_SLOTS;
        if button(ui, "addslot", "＋ 新增档位", Btn::Ghost, iw).clicked() && can_add {
            let last = *app.edit.slots.last().unwrap();
            let nx = ((last.x as f32 * 2.0) as u16).clamp(MIN_DPI, MAX_DPI);
            let ny = ((last.y as f32 * 2.0) as u16).clamp(MIN_DPI, MAX_DPI);
            app.edit.slots.push(DpiSlot { x: nx, y: ny });
            app.dpi_sel = app.edit.slots.len() - 1;
            app.mark_dirty();
        }
        ui.add_space(4.0);
        let can_del = app.edit.slots.len() > 1;
        if button(ui, "delslot", "－ 删除当前档", Btn::Ghost, iw).clicked() && can_del {
            app.edit.slots.remove(sel_index(app));
            if app.edit.active_index >= app.edit.slots.len() {
                app.edit.active_index = app.edit.slots.len() - 1;
            }
            app.dpi_sel = app.dpi_sel.min(app.edit.slots.len() - 1);
            app.mark_dirty();
        }
    });
}

fn sel_index(app: &App) -> usize {
    app.dpi_sel.min(app.edit.slots.len().saturating_sub(1))
}

/// 右卡：色带滑杆（官方 A HUB 同款交互）
fn edit_card(app: &mut App, ui: &mut Ui, cw: f32, sel: usize, indep: bool) {
    if app.edit.slots.is_empty() {
        return;
    }
    let sel = sel.min(app.edit.slots.len() - 1);
    card_auto(ui, cw, |ui| {
        let iw = inner(cw);

        // 头部：标题 + 右侧「独立 XY」开关
        let (hrect, _) = ui.allocate_exact_size(Vec2::new(iw, 24.0), Sense::hover());
        {
            let p = ui.painter();
            let g = p.layout(
                format!("档 {} DPI 设置", sel + 1),
                egui::FontId::proportional(FS_H2),
                TEXT,
                f32::INFINITY,
            );
            p.galley(
                Pos2::new(hrect.min.x, hrect.center().y - g.size().y * 0.5),
                g,
                TEXT,
            );
            let lg = p.layout(
                "横向X轴与纵向Y轴独立设置".to_string(),
                f_tiny(),
                MUTED,
                f32::INFINITY,
            );
            p.galley(
                Pos2::new(
                    hrect.max.x - lg.size().x - 46.0,
                    hrect.center().y - lg.size().y * 0.5,
                ),
                lg,
                MUTED,
            );
        }
        let sw_rect = Rect::from_min_size(
            Pos2::new(hrect.max.x - 40.0, hrect.center().y - 11.0),
            Vec2::new(40.0, 22.0),
        );
        let mut indep_local = indep;
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(sw_rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                switch(ui, "dpiindep", &mut indep_local);
            },
        );
        if indep_local != indep {
            app.dpi_independent = indep_local;
            if !indep_local {
                let x = app.edit.slots[sel].x;
                app.edit.slots[sel].y = x;
            }
            app.mark_dirty();
        }

        ui.add_space(14.0);

        // X 轴
        axis_row(app, ui, "dpix", "X 轴 DPI", sel, true, iw, indep);
        if indep {
            ui.add_space(10.0);
            axis_row(app, ui, "dpiy", "Y 轴 DPI", sel, false, iw, indep);
        }

        ui.add_space(12.0);
        rule(ui, iw);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let is_active = sel == app.edit.active_index;
            if is_active {
                tinted(ui, "这一档就是鼠标上正在使用的档位", OK);
            } else if button(ui, "setactive", "把这个档位设为当前生效", Btn::Soft, 200.0).clicked()
            {
                app.edit.active_index = sel;
                app.mark_dirty();
            }
        });
        ui.add_space(6.0);
        tinted(
            ui,
            &format!(
                "双轴写入值：{} × {}",
                app.edit.slots[sel].x, app.edit.slots[sel].y
            ),
            FAINT,
        );
    });
}

/// 一行：轴标签 + 步进器 + 色带滑杆
fn axis_row(
    app: &mut App,
    ui: &mut Ui,
    id: &str,
    label: &str,
    sel: usize,
    is_x: bool,
    iw: f32,
    indep: bool,
) {
    if app.edit.slots.is_empty() {
        return;
    }
    let sel = sel.min(app.edit.slots.len() - 1);
    let cur = if is_x {
        app.edit.slots[sel].x
    } else {
        app.edit.slots[sel].y
    };
    let mut newv = cur;
    ui.horizontal(|ui| {
        let g = ui
            .painter()
            .layout(label.to_string(), f_small(), TEXT, f32::INFINITY);
        let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
        ui.painter().galley(r.min, g, TEXT);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let plus = button(ui, &format!("{}p", id), "›", Btn::Ghost, 26.0);
            if anim::hold_repeat(ui, &plus, 0.32, 0.028) {
                newv = (cur + 50).min(MAX_DPI);
            }
            let vg = ui.painter().layout(
                format!("{}", cur),
                egui::FontId::proportional(13.0),
                TEXT,
                f32::INFINITY,
            );
            let (vr, _) = ui.allocate_exact_size(vg.size(), Sense::hover());
            ui.painter().galley(vr.min, vg, TEXT);
            let minus = button(ui, &format!("{}m", id), "‹", Btn::Ghost, 26.0);
            if anim::hold_repeat(ui, &minus, 0.32, 0.028) {
                newv = cur.saturating_sub(50).max(MIN_DPI);
            }
        });
    });

    let mut v = newv as f32;
    band_slider(
        ui,
        id,
        &mut v,
        MIN_DPI as f32,
        MAX_DPI as f32,
        50.0,
        &TICKS,
        iw,
        true,
    );
    let vv = (v.round() as u16).clamp(MIN_DPI, MAX_DPI);
    if vv != cur {
        if is_x {
            app.edit.slots[sel].x = vv;
            if !indep {
                app.edit.slots[sel].y = vv;
            }
        } else {
            app.edit.slots[sel].y = vv;
        }
        app.mark_dirty();
    }
}
