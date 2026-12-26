use crate::anim as anim;
use crate::app::App;
use crate::model::{preset_precision, polling_to_hz, MAX_DPI, MIN_DPI, PRESETS};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, FontId, Id, Layout, Pos2, Rect, Sense, Stroke, Ui, Vec2};

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    // 握手/读快照要几秒，只有真的连接失败才报「未检测到设备」；
    // 刚启动的头两秒一律按「正在连接」处理。
    let (link_connected, link_error) = match app.link.state.lock() {
        Ok(s) => (s.connected, s.error.is_some()),
        Err(_) => (false, false),
    };
    // 设备句柄已经打开（link_connected）但快照还没读完，也算「正在连接」，
    // 不能因为读寄存器慢两秒就报「未检测到设备」。
    let warming = !connected
        && (link_connected || (!link_error && app.opened.elapsed().as_secs_f32() < 2.5));
    let (badge_text, badge_tone) = if connected {
        ("板载已连接", Tone::Ok)
    } else if warming {
        ("正在连接…", Tone::Neutral)
    } else {
        ("未检测到设备", Tone::Bad)
    };
    heading(
        app,
        ui,
        w,
        "device overview",
        "概览",
        "设备状态、电量、当前档位与固件的一屏总览。",
        Some((badge_text, badge_tone)),
    );
    ui.add_space(14.0);

    let live = app.live.clone();
    let fw = app
        .snap
        .as_ref()
        .map(|s| s.fw_version.clone())
        .unwrap_or_default();
    let (dpi_x, dpi_y) = (live.dpi_x.max(0), live.dpi_y.max(0));
    let polling = app
        .snap
        .as_ref()
        .map(|s| polling_to_hz(s.polling_code))
        .unwrap_or(0);
    let scan_hz = app.edit.key_scan_hz;
    let group = app.edit.active_group + 1;

    // ---------- 第一行：电量仪表 + 设备信息
    let h1 = 326.0;
    cols2(
        ui,
        app,
        w,
        GAP,
        h1,
        0.62,
        |_app, ui, cw| {
            card(ui, Vec2::new(cw, h1), |ui| {
                let iw = inner(cw);
                eyebrow(ui, "battery");
                h2(ui, "当前电量");
                ui.add_space(2.0);
                para(
                    ui,
                    "数据来自鼠标状态广播（约 3 秒一帧）；插线时同步显示充电状态。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let (charge_text, charge_tone) = if live.battery < 0 {
                        (
                            if connected { "读取电量中" } else { "电量未知" },
                            Tone::Neutral,
                        )
                    } else if live.charging {
                        ("充电中", Tone::Accent)
                    } else {
                        ("电池供电", Tone::Neutral)
                    };
                    badge(ui, charge_text, charge_tone);
                    ui.add_space(6.0);
                    let link_text = if live.battery < 0 && live.connection == "未连接" {
                        "链路待状态包".to_string()
                    } else {
                        live.connection.clone()
                    };
                    badge(ui, &link_text, Tone::Neutral);
                    ui.add_space(6.0);
                    badge(
                        ui,
                        &format!("固件 {}", dash(&fw)),
                        Tone::Neutral,
                    );
                });
                ui.add_space(6.0);
                let frac = (live.battery.max(0) as f32 / 100.0).clamp(0.0, 1.0);
                let color = if live.battery >= 0 && live.battery < 20 {
                    BAD
                } else {
                    ACCENT
                };
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    dial(
                        ui,
                        150.0,
                        frac,
                        &if live.battery < 0 {
                            if connected { "读取中".to_string() } else { "—".to_string() }
                        } else {
                            format!("{}%", live.battery)
                        },
                        "剩余电量",
                        color,
                    );
                });
            });
        },
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h1), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "设备信息", "只读");
                ui.add_space(8.0);
                kv(ui, iw, "型号", "Rapoo VT3S");
                kv(
                    ui,
                    iw,
                    "VID : PID",
                    &format!("24AE : {:04X}", app.link.state.lock().map(|s| s.pid).unwrap_or(0)),
                );
                kv(
                    ui,
                    iw,
                    "链路",
                    if live.connection == "未连接" { "—" } else { &live.connection },
                );
                kv(ui, iw, "固件版本", &dash(&fw));
                kv(ui, iw, "当前配置组", &format!("第 {} 组", group));
                rule(ui, iw);
                kv(
                    ui,
                    iw,
                    "当前 DPI",
                    &if dpi_x > 0 {
                        format!("{} / {}", dpi_x, dpi_y)
                    } else {
                        "—".to_string()
                    },
                );
                kv(
                    ui,
                    iw,
                    "回报率",
                    &if polling > 0 {
                        format!("{} Hz", polling)
                    } else {
                        "—".to_string()
                    },
                );
                kv(ui, iw, "按键扫描率", &format!("{} Hz", scan_hz));
                rule(ui, iw);
                kv(
                    ui,
                    iw,
                    "板载写入",
                    if app.dirty { "有未写入修改" } else { "与板载一致" },
                );
            });
        },
    );
    ui.add_space(GAP);

    // ---------- 第二行：三张状态卡（点数字就地改值，改完自动写板载）
    let h2h = 136.0;
    let values = [
        (
            "当前档位 DPI",
            if dpi_x > 0 {
                format!("{}", dpi_x)
            } else {
                "—".to_string()
            },
            "counts / inch",
        ),
        (
            "回报率",
            if polling > 0 {
                format!("{}", polling)
            } else {
                "—".to_string()
            },
            "Hz · 轮询",
        ),
        ("按键扫描率", format!("{}", scan_hz), "Hz · 实验项"),
    ];
    cols3(ui, w, GAP, h2h, |i, ui, cw| {
        let iw = inner(cw);
        let editing = app.ov_edit == Some(i);
        let (label, value, unit) = &values[i];
        let mut close = false;
        let rect = card(ui, Vec2::new(cw, h2h), |ui| {
            if !editing {
                stat_row(ui, iw, label, value, unit, Some("点数字修改"));
                return;
            }
            // 编辑态：点卡片空白处收起（先注册，后面的 −/+ 优先级更高）
            let bg = ui.interact(ui.max_rect(), Id::new(("ov_bg", i)), Sense::click());
            if bg.clicked() {
                close = true;
            }
            label_line(ui, iw, label, "点空白收起");
            ui.add_space(8.0);
            match i {
                0 => {
                    // DPI：改的是当前档位，X/Y 一起改
                    let idx = app
                        .edit
                        .active_index
                        .min(app.edit.slots.len().saturating_sub(1));
                    let cur = app.edit.slots.get(idx).map(|s| s.x).unwrap_or(800);
                    let (dec, inc) = big_stepper(
                        ui,
                        ("ov_dpi", i),
                        iw,
                        &format!("{}", cur),
                        cur > MIN_DPI,
                        cur < MAX_DPI,
                    );
                    let mut v = cur;
                    if dec {
                        v = v.saturating_sub(50).max(MIN_DPI);
                    }
                    if inc {
                        v = v.saturating_add(50).min(MAX_DPI);
                    }
                    if (dec || inc) && v != cur {
                        if let Some(slot) = app.edit.slots.get_mut(idx) {
                            slot.x = v;
                            slot.y = v;
                        }
                        app.dpi_sel = app.edit.active_index;
                        app.mark_dirty();
                    }
                    ui.add_space(6.0);
                    para(
                        ui,
                        "− / + 每次 50 DPI，改完自动写入板载。",
                        f_tiny(),
                        FAINT,
                        iw,
                    );
                }
                1 => {
                    let sel = poll_index(app.edit.polling_hz);
                    let (dec, inc) = big_stepper(
                        ui,
                        ("ov_poll", i),
                        iw,
                        &format!("{}", POLL_HZ[sel]),
                        sel > 0,
                        sel + 1 < POLL_HZ.len(),
                    );
                    let next = if dec {
                        Some(sel - 1)
                    } else if inc {
                        Some(sel + 1)
                    } else {
                        None
                    };
                    if let Some(n) = next {
                        app.edit.polling_hz = POLL_HZ[n];
                        app.mark_dirty();
                    }
                    ui.add_space(6.0);
                    para(
                        ui,
                        "1000 / 2000 / 4000 / 8000 之间切，自动写入。",
                        f_tiny(),
                        FAINT,
                        iw,
                    );
                }
                _ => {
                    let sel = poll_index(app.edit.key_scan_hz);
                    let (dec, inc) = big_stepper(
                        ui,
                        ("ov_scan", i),
                        iw,
                        &format!("{}", POLL_HZ[sel]),
                        sel > 0,
                        sel + 1 < POLL_HZ.len(),
                    );
                    let next = if dec {
                        Some(sel - 1)
                    } else if inc {
                        Some(sel + 1)
                    } else {
                        None
                    };
                    if let Some(n) = next {
                        app.edit.key_scan_hz = POLL_HZ[n];
                        app.mark_dirty();
                    }
                    ui.add_space(6.0);
                    para(
                        ui,
                        "官方界面没暴露，固件真吃这个字节；自动写入。",
                        f_tiny(),
                        FAINT,
                        iw,
                    );
                }
            }
        });
        if editing {
            if close || ui.input(|k| k.key_pressed(egui::Key::Escape)) {
                app.ov_edit = None;
            }
        } else if card_hit(ui, rect, ("ov_open", i)).clicked() {
            app.ov_edit = Some(i);
        }
    });
    ui.add_space(GAP);

    // ---------- 第三行：预设方案
    let h3 = 178.0;
    card(ui, Vec2::new(w, h3), |ui| {
        let iw = inner(w);
        card_head(ui, iw, "预设方案", "一键写入板载");
        ui.add_space(2.0);
        para(
            ui,
            "点一下把整组参数灌进编辑区，随即自动写入板载。写入前会逐项与当前板载值比对，只写差异。",
            f_tiny(),
            FAINT,
            iw,
        );
        ui.add_space(12.0);
        let n = PRESETS.len() as f32;
        let tile_w = ((iw - GAP * (n - 1.0)) / n).floor();
        let tile_h = 74.0;
        let (row, _) = ui.allocate_exact_size(Vec2::new(iw, tile_h), Sense::hover());
        for (i, preset) in PRESETS.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(row.min.x + (tile_w + GAP) * i as f32, row.min.y),
                Vec2::new(tile_w, tile_h),
            );
            let resp = ui.interact(r, egui::Id::new(("preset", i)), Sense::click());
            if resp.hovered() {
                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
            }
            let p = ui.painter();
            let hot = crate::anim::ease_on(ui, resp.id.with("hot"), resp.hovered(), 0.045);
            let lift = crate::anim::press_scale(ui, resp.id.with("press"), &resp, 0.985);
            p.rect(
                Rect::from_center_size(r.center(), r.size() * lift),
                round(R_SM + 2.0),
                crate::anim::mix(PANEL, PANEL_RAISED, hot),
                egui::Stroke {
                    width: 1.0,
                    color: crate::anim::mix(BORDER_SOFT, BORDER, hot),
                },
            );
            let tag = p.layout(format!("P{:02}", i + 1), f_tiny(), FAINT, f32::INFINITY);
            p.galley(Pos2::new(r.min.x + 14.0, r.min.y + 12.0), tag, FAINT);
            let name = p.layout(
                preset.name.to_string(),
                egui::FontId::proportional(15.0),
                TEXT,
                f32::INFINITY,
            );
            p.galley(Pos2::new(r.min.x + 14.0, r.min.y + 28.0), name, TEXT);
            let note_g = p.layout(preset.note.to_string(), f_tiny(), MUTED, tile_w - 24.0);
            p.galley(Pos2::new(r.min.x + 14.0, r.min.y + 50.0), note_g, MUTED);
            if resp.clicked() {
                app.edit = (preset.settings)();
                app.dpi_sel = app.edit.active_index;
                app.mark_dirty();
                let name = preset.name.to_string();
                let now = ui.input(|i| i.time);
                app.toast(format!("已载入「{}」预设并写入板载", name), now);
            }
        }
    });

    let _ = preset_precision;
}

const POLL_HZ: [u16; 4] = [1000, 2000, 4000, 8000];

fn poll_index(hz: u16) -> usize {
    POLL_HZ.iter().position(|v| *v == hz).unwrap_or(0)
}

/// 标签行：左边小字标题，右边可选的操作提示。
fn label_line(ui: &mut Ui, iw: f32, label: &str, hint: &str) {
    let g = ui.painter().layout(label.to_owned(), f_tiny(), FAINT, f32::INFINITY);
    let (r, _) = ui.allocate_exact_size(Vec2::new(iw, g.size().y), Sense::hover());
    ui.painter().galley(r.min, g, FAINT);
    if !hint.is_empty() {
        let hg = ui.painter().layout(hint.to_owned(), f_tiny(), MUTED, f32::INFINITY);
        if hg.size().x + 10.0 < iw {
            ui.painter()
                .galley(Pos2::new(r.max.x - hg.size().x, r.min.y), hg, MUTED);
        }
    }
}

/// 与三卡原样式一致的大数字块，右上角带「点数字修改」提示。
fn stat_row(ui: &mut Ui, iw: f32, label: &str, value: &str, unit: &str, hint: Option<&str>) {
    label_line(ui, iw, label, hint.unwrap_or(""));
    ui.add_space(6.0);
    let vg = ui
        .painter()
        .layout(value.to_owned(), FontId::proportional(24.0), TEXT, f32::INFINITY);
    let (vr, _) = ui.allocate_exact_size(vg.size(), Sense::hover());
    ui.painter().galley(vr.min, vg, TEXT);
    if !unit.is_empty() {
        let ug = ui
            .painter()
            .layout(unit.to_owned(), f_tiny(), FAINT, f32::INFINITY);
        let (ur, _) = ui.allocate_exact_size(ug.size(), Sense::hover());
        ui.painter().galley(ur.min, ug, FAINT);
    }
}

/// 编辑态的大号数字步进条：−  数值  ＋
fn big_stepper(
    ui: &mut Ui,
    id: (&str, usize),
    iw: f32,
    text: &str,
    can_dec: bool,
    can_inc: bool,
) -> (bool, bool) {
    let h = 42.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(iw, h), Sense::hover());
    {
        let p = ui.painter();
        p.rect_filled(rect, round(999.0), PANEL_RAISED);
        p.rect_stroke(
            rect,
            round(999.0),
            Stroke::new(1.0_f32, BORDER_SOFT),
        );
        let g = p.layout(
            text.to_owned(),
            FontId::proportional(21.0),
            TEXT,
            (iw - 84.0).max(40.0),
        );
        p.galley(
            Pos2::new(
                rect.center().x - g.size().x * 0.5,
                rect.center().y - g.size().y * 0.5,
            ),
            g,
            TEXT,
        );
    }
    let dec = step_button(
        ui,
        Id::new((id, "d")),
        Pos2::new(rect.min.x + 21.0, rect.center().y),
        "−",
        can_dec,
    );
    let inc = step_button(
        ui,
        Id::new((id, "i")),
        Pos2::new(rect.max.x - 21.0, rect.center().y),
        "+",
        can_inc,
    );
    (
        anim::hold_repeat(ui, &dec, 0.30, 0.028),
        anim::hold_repeat(ui, &inc, 0.30, 0.028),
    )
}

fn step_button(ui: &mut Ui, id: Id, center: Pos2, label: &str, enabled: bool) -> egui::Response {
    let r = Rect::from_center_size(center, Vec2::splat(30.0));
    let resp = ui.interact(r, id, Sense::click());
    let hot = enabled && resp.hovered();
    if hot {
        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
    }
    let hov = anim::ease_on(ui, id.with("hov"), hot, 0.03);
    let sc = anim::press_scale(ui, id.with("pr"), &resp, 0.9);
    let rad = 15.0 * sc;
    {
        let p = ui.painter();
        p.circle_filled(center, rad, anim::mix(PANEL, ACCENT_SOFT, hov));
        p.circle_stroke(center, rad, Stroke::new(1.0_f32, BORDER));
        let fg = if enabled { TEXT } else { FAINT };
        let g = p.layout(
            label.to_owned(),
            FontId::proportional(17.0 * sc),
            fg,
            f32::INFINITY,
        );
        p.galley(
            Pos2::new(
                center.x - g.size().x * 0.5,
                center.y - g.size().y * 0.5,
            ),
            g,
            fg,
        );
    }
    resp
}


