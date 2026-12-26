use crate::app::App;
use crate::model::{DpiSlot, MAX_SLOTS, MAX_DPI, MIN_DPI};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Pos2, Sense, Ui, Vec2};

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "sensitivity",
        "DPI 设置",
        "档位数量、单档双轴数值与当前生效档位，全部写入板载寄存器。",
        Some((
            if connected { "板载已连接" } else { "未连接" },
            if connected { Tone::Ok } else { Tone::Bad },
        )),
    );
    ui.add_space(14.0);

    if app.dpi_sel >= app.edit.slots.len() {
        app.dpi_sel = app.edit.slots.len().saturating_sub(1);
    }
    let sel = app.dpi_sel;

    let h1 = 344.0;
    cols2(
        ui,
        app,
        w,
        GAP,
        h1,
        0.44,
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h1), |ui| {
                let iw = inner(cw);
                card_head(
                    ui,
                    iw,
                    "档位",
                    &format!("{} / {} 档", app.edit.slots.len(), MAX_SLOTS),
                );
                ui.add_space(10.0);
                let rows = app.edit.slots.len();
                for i in 0..rows {
                    let slot = app.edit.slots[i];
                    let label = format!("档 {}    {} × {}", i + 1, slot.x, slot.y);
                    let is_sel = i == sel;
                    let active = i == app.edit.active_index;
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(iw, 32.0), Sense::hover());
                    let resp = ui.interact(rect, egui::Id::new(("slot", i)), Sense::click());
                    if resp.hovered() {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                    }
                    let p = ui.painter();
                    let (bg, fg, border) = if is_sel {
                        (accent_soft(24), ACCENT_STRONG, alpha(ACCENT, 110))
                    } else if resp.hovered() {
                        (PANEL_RAISED, TEXT, BORDER)
                    } else {
                        (PANEL, MUTED, BORDER_SOFT)
                    };
                    p.rect(
                        rect,
                        round(R_XS + 2.0),
                        bg,
                        egui::Stroke {
                            width: 1.0,
                            color: border,
                        },
                    );
                    let g = p.layout(label, f_small(), fg, f32::INFINITY);
                    p.galley(
                        Pos2::new(rect.min.x + 12.0, rect.center().y - g.size().y * 0.5),
                        g,
                        fg,
                    );
                    if active {
                        let tag = p.layout("生效中".to_string(), f_tiny(), OK, f32::INFINITY);
                        p.galley(
                            Pos2::new(
                                rect.max.x - tag.size().x - 12.0,
                                rect.center().y - tag.size().y * 0.5,
                            ),
                            tag,
                            OK,
                        );
                    }
                    if resp.clicked() {
                        app.dpi_sel = i;
                    }
                    ui.add_space(6.0);
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let can_add = app.edit.slots.len() < MAX_SLOTS;
                    if button(ui, "addslot", "＋ 增加档位", Btn::Ghost, 108.0).clicked() && can_add {
                        let last = *app.edit.slots.last().unwrap();
                        app.edit.slots.push(DpiSlot {
                            x: (last.x as f32 * 2.0).min(MAX_DPI as f32) as u16,
                            y: (last.y as f32 * 2.0).min(MAX_DPI as f32) as u16,
                        });
                        app.mark_dirty();
                    }
                    ui.add_space(8.0);
                    let can_del = app.edit.slots.len() > 1;
                    if button(ui, "delslot", "－ 删除末档", Btn::Ghost, 108.0).clicked() && can_del {
                        app.edit.slots.pop();
                        if app.edit.active_index >= app.edit.slots.len() {
                            app.edit.active_index = app.edit.slots.len() - 1;
                        }
                        app.dpi_sel = app.dpi_sel.min(app.edit.slots.len() - 1);
                        app.mark_dirty();
                    }
                });
            });
        },
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h1), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, &format!("档 {} 编辑", sel + 1), "即时生效于编辑区");
                ui.add_space(6.0);
                para(
                    ui,
                    "X / Y 可独立设置（双轴不对称 DPI）。改完点顶栏「应用到鼠标」写入 0x88 / 0xC8 两张表。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(14.0);

                let mut xv = app.edit.slots[sel].x as f32;
                slider_row(
                    ui,
                    "dpix",
                    "X 轴 DPI",
                    &mut xv,
                    MIN_DPI as f32,
                    MAX_DPI as f32,
                    50.0,
                    iw,
                    |v| format!("{:.0}", v),
                );
                if xv != app.edit.slots[sel].x as f32 {
                    app.edit.slots[sel].x = xv as u16;
                    app.mark_dirty();
                }
                ui.add_space(8.0);
                let mut yv = app.edit.slots[sel].y as f32;
                slider_row(
                    ui,
                    "dpiy",
                    "Y 轴 DPI",
                    &mut yv,
                    MIN_DPI as f32,
                    MAX_DPI as f32,
                    50.0,
                    iw,
                    |v| format!("{:.0}", v),
                );
                if yv != app.edit.slots[sel].y as f32 {
                    app.edit.slots[sel].y = yv as u16;
                    app.mark_dirty();
                }
                ui.add_space(10.0);
                let mut same = app.edit.slots[sel].x == app.edit.slots[sel].y;
                let resp = ui.horizontal(|ui| {
                    let r = switch(ui, "syncxy", &mut same);
                    ui.add_space(8.0);
                    let g = ui
                        .painter()
                        .layout("XY 同步".to_string(), f_small(), TEXT, f32::INFINITY);
                    let (rr, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                    ui.painter().galley(rr.min, g, TEXT);
                    r
                });
                if resp.inner.changed() && same {
                    let x = app.edit.slots[sel].x;
                    app.edit.slots[sel].y = x;
                    app.mark_dirty();
                }
                ui.add_space(10.0);
                rule(ui, iw);
                let is_active = sel == app.edit.active_index;
                if !is_active
                    && button(ui, "setactive", "把这个档位设为当前生效", Btn::Soft, iw.min(220.0))
                        .clicked()
                {
                    app.edit.active_index = sel;
                    app.mark_dirty();
                }
                if is_active {
                    tinted(ui, "这一档就是鼠标上正在使用的档位", OK);
                }
            });
        },
    );
    ui.add_space(GAP);

    // ---------- 档位总表
    let h2h = 156.0;
    card(ui, Vec2::new(w, h2h), |ui| {
        let iw = inner(w);
        card_head(ui, iw, "档位表", "寄存器 0x96 / 0x88 / 0xC8");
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
