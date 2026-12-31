use crate::anim as anim;
use crate::app::App;
use crate::model::{polling_to_hz, PerfMode, MAX_DPI, MIN_DPI};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Color32, Id, Layout, Pos2, Rect, Sense, Stroke, Ui, Vec2};

/// 概览卡里换档位的左右小箭头：手绘 chevron，hover 出浅底圆，点一次挪一档
fn mode_arrow(ui: &mut Ui, id: &str, dir: i32, enabled: bool) -> bool {
    let size = 24.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let rid = Id::new(id);
    let resp = ui.interact(rect, rid, Sense::click());
    let hot = resp.hovered() && enabled;
    if hot {
        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
    }
    if hot {
        ui.painter()
            .circle_filled(rect.center(), size * 0.5, ACCENT_SOFT);
    }
    let color = if !enabled {
        FAINT
    } else if hot {
        TEXT
    } else {
        MUTED
    };
    let c = rect.center();
    let apex = Pos2::new(c.x + 2.6 * dir as f32, c.y);
    let back = Pos2::new(c.x - 2.0 * dir as f32, c.y);
    let st = Stroke {
        width: 1.7,
        color,
    };
    ui.painter()
        .line_segment([Pos2::new(back.x, back.y - 5.0), apex], st);
    ui.painter()
        .line_segment([Pos2::new(back.x, back.y + 5.0), apex], st);
    resp.clicked() && enabled
}

/// 在回报率允许的档位区间里循环换档：dir=1 下一档，dir=-1 上一档
fn step_mode(cur: Option<PerfMode>, lo: u8, hi: u8, dir: i32) -> PerfMode {
    let lo_i = lo as i32;
    let span = (hi as i32 - lo_i + 1).max(1);
    let base = match cur {
        Some(m) => {
            let c = m as i32;
            if c < lo_i || c > hi as i32 {
                if dir > 0 {
                    lo_i - 1
                } else {
                    hi as i32 + 1
                }
            } else {
                c
            }
        }
        None => lo_i - 1,
    };
    let next = (base - lo_i + dir).rem_euclid(span) + lo_i;
    PerfMode::from_code(next as u8).unwrap_or(PerfMode::Office)
}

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
    let dpi_x = live.dpi_x.max(0);
    let polling = app
        .snap
        .as_ref()
        .map(|s| polling_to_hz(s.polling_code))
        .unwrap_or(0);
    let scan_hz = app.edit.key_scan_hz;
    // ---------- 第一行：电量仪表 + 性能状态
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
                    "实时读取：优先 0x07 状态广播，广播间隔较长时用只读 Feature 0x08 补采；插线时同步显示充电状态。",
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
                card_head(ui, iw, "性能状态", "");
                ui.add_space(16.0);

                let now = ui.input(|i| i.time);
                let (lo, hi) = PerfMode::allowed_for_polling(app.edit.polling_hz);
                let mode = PerfMode::from_code(app.edit.performance_blob[0]);
                let mut pick: Option<PerfMode> = None;

                para(ui, "性能模式", f_tiny(), MUTED, iw);
                ui.add_space(1.0);
                ui.horizontal(|ui| {
                    if mode_arrow(ui, "ov-mode-prev", -1, lo < hi) {
                        pick = Some(step_mode(mode, lo, hi, -1));
                    }
                    let lab = ui
                        .add(
                            egui::Label::new(
                                egui::RichText::new(mode.map(PerfMode::name).unwrap_or("—"))
                                    .size(21.0)
                                    .color(TEXT),
                            )
                            .selectable(false)
                            .sense(Sense::click()),
                        )
                        .on_hover_text("点名字或箭头换档");
                    if lab.hovered() {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                    }
                    if lab.clicked() {
                        pick = Some(step_mode(mode, lo, hi, 1));
                    }
                    if mode_arrow(ui, "ov-mode-next", 1, lo < hi) {
                        pick = Some(step_mode(mode, lo, hi, 1));
                    }
                    ui.add_space(2.0);
                    para(
                        ui,
                        &match mode {
                            Some(m) => m.en().to_string(),
                            None => String::new(),
                        },
                        f_tiny(),
                        FAINT,
                        (iw * 0.5).min(160.0),
                    );
                });
                para(
                    ui,
                    &match mode {
                        Some(m) => m.detail().to_string(),
                        None => "未识别的档位，点箭头重新选一档".to_string(),
                    },
                    f_tiny(),
                    FAINT,
                    iw,
                );
                if let Some(m) = pick {
                    if m as u8 != app.edit.performance_blob[0] {
                        match app.edit.apply_perf_mode(m) {
                            Err(msg) => app.toast(msg, now),
                            Ok(_) => app.mark_dirty(),
                        }
                    }
                }

                ui.add_space(18.0);
                rule(ui, iw);
                ui.add_space(16.0);

                para(ui, "通讯协议", f_tiny(), MUTED, iw);
                ui.add_space(6.0);
                let mut sel = if app.edit.rf_protocol == 2 { 1 } else { 0 };
                if segmented(
                    ui,
                    "ov-proto",
                    &["高效 turbo", "初始协议"],
                    &mut sel,
                    (iw * 0.94).min(360.0),
                ) {
                    app.edit.rf_protocol = if sel == 1 { 2 } else { 0 };
                    app.mark_dirty();
                }
                ui.add_space(4.0);
                para(ui, "三组共用 · 切换后立即生效", f_tiny(), FAINT, iw);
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
                    let cur = POLL_HZ.get(sel).copied().unwrap_or(POLL_HZ[0]);
                    let (dec, inc) = big_stepper(
                        ui,
                        ("ov_poll", i),
                        iw,
                        &format!("{}", cur),
                        sel > 0,
                        sel + 1 < POLL_HZ.len(),
                    );
                    // 越界一律 None：低档再按「−」/ 高档再按「+」都不会算出非法下标
                    if let Some(hz) = step_pick(sel, POLL_HZ.len(), dec, inc)
                        .and_then(|n| POLL_HZ.get(n).copied())
                    {
                        app.edit.polling_hz = hz;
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
                    let cur = POLL_HZ.get(sel).copied().unwrap_or(POLL_HZ[0]);
                    let (dec, inc) = big_stepper(
                        ui,
                        ("ov_scan", i),
                        iw,
                        &format!("{}", cur),
                        sel > 0,
                        sel + 1 < POLL_HZ.len(),
                    );
                    if let Some(hz) = step_pick(sel, POLL_HZ.len(), dec, inc)
                        .and_then(|n| POLL_HZ.get(n).copied())
                    {
                        app.edit.key_scan_hz = hz;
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

    // ---------- 第三行：预设方案（写死的 4 个已删，改成自己增删）
    let h3 = 178.0;
    card(ui, Vec2::new(w, h3), |ui| {
        let iw = inner(w);
        let now = ui.input(|i| i.time);
        let mut naming = app.preset_name.take();
        let mut del = app.preset_del.take();
        if let Some((_, at)) = del {
            if now - at > 4.0 {
                del = None;
            }
        }

        // 标题行：左标题 + 右计数
        let (hrow, _) = ui.allocate_exact_size(Vec2::new(iw, 22.0), Sense::hover());
        {
            let p = ui.painter();
            let tg = p.layout(
                "预设方案".to_string(),
                FontId::proportional(15.0),
                TEXT,
                f32::INFINITY,
            );
            p.galley(
                Pos2::new(hrow.min.x, hrow.center().y - tg.size().y * 0.5),
                tg,
                TEXT,
            );
            let right = format!(
                "{}/{} · 自己增删",
                app.presets.len(),
                crate::presets::MAX_PRESETS
            );
            let rg = p.layout(right, f_tiny(), FAINT, f32::INFINITY);
            p.galley(
                Pos2::new(hrow.max.x - rg.size().x, hrow.center().y - rg.size().y * 0.5),
                rg,
                FAINT,
            );
        }
        ui.add_space(2.0);
        para(
            ui,
            "点一下把整组参数写进板载（只写差异）；＋ 把当前参数存成方案 · 改 重命名 · × 删除。",
            f_tiny(),
            FAINT,
            iw,
        );
        ui.add_space(12.0);

        let tile_h = 74.0;
        let (row, _) = ui.allocate_exact_size(Vec2::new(iw, tile_h), Sense::hover());

        if let Some((idx, buf, _)) = naming.as_mut() {
            // 命名 / 改名：整行换成输入框
            if let Some(ok) = preset_name_row(ui, row, *idx, buf) {
                if ok {
                    if let Some(name) = crate::presets::clean_name(buf) {
                        match *idx {
                            Some(i) if i < app.presets.len() => {
                                app.presets[i].name = name.clone();
                                crate::presets::save(&app.presets);
                                app.toast(format!("已改名为「{}」", name), now);
                            }
                            _ => {
                                if app.presets.len() < crate::presets::MAX_PRESETS {
                                    app.presets.push(crate::presets::UserPreset {
                                        name: name.clone(),
                                        settings: app.edit.clone(),
                                    });
                                    crate::presets::save(&app.presets);
                                    app.toast(
                                        format!("已把当前参数存成「{}」", name),
                                        now,
                                    );
                                }
                            }
                        }
                    }
                }
                naming = None;
            }
        } else {
            let total = app.presets.len();
            let tiles: Vec<(String, String)> = app
                .presets
                .iter()
                .map(|p| (p.name.clone(), preset_note(&p.settings)))
                .collect();
            let mut action: Option<PresetAct> = None;
            if total == 0 {
                // 空状态：一整条虚线区，点一下存方案
                let r = Rect::from_min_size(row.min, Vec2::new(iw, tile_h));
                let resp = ui.interact(r, Id::new("preset_empty"), Sense::click());
                if resp.hovered() {
                    ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                }
                let hot = crate::anim::ease_on(ui, resp.id.with("hot"), resp.hovered(), 0.045);
                let p = ui.painter();
                p.rect(
                    r,
                    round(R_SM + 2.0),
                    crate::anim::mix(PANEL_RAISED, PANEL, hot),
                    Stroke {
                        width: 1.0,
                        color: crate::anim::mix(BORDER, ACCENT, hot * 0.35),
                    },
                );
                let t1 = p.layout(
                    "＋ 把当前这组参数存成方案".to_string(),
                    FontId::proportional(14.5),
                    TEXT,
                    f32::INFINITY,
                );
                p.galley(
                    Pos2::new(r.center().x - t1.size().x * 0.5, r.center().y - 20.0),
                    t1,
                    TEXT,
                );
                let t2 = p.layout(
                    "出厂预设已经删了，这里只放你自己调好、自己命名的方案".to_string(),
                    f_tiny(),
                    FAINT,
                    f32::INFINITY,
                );
                p.galley(
                    Pos2::new(r.center().x - t2.size().x * 0.5, r.center().y + 2.0),
                    t2,
                    FAINT,
                );
                if resp.clicked() {
                    naming = Some((None, String::new(), true));
                }
            } else {
                let cols = 4.0;
                let tile_w = ((iw - GAP * (cols - 1.0)) / cols).floor();
                for (i, (name, note)) in tiles.iter().enumerate() {
                    let r = Rect::from_min_size(
                        Pos2::new(row.min.x + (tile_w + GAP) * i as f32, row.min.y),
                        Vec2::new(tile_w, tile_h),
                    );
                    let resp = ui.interact(r, Id::new(("preset", i)), Sense::click());
                    if resp.hovered() {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                    }
                    let hot = crate::anim::ease_on(ui, resp.id.with("hot"), resp.hovered(), 0.045);
                    let lift = crate::anim::press_scale(ui, resp.id.with("press"), &resp, 0.985);
                    let confirming = matches!(del, Some((d, _)) if d == i);
                    let xr = Rect::from_min_size(
                        Pos2::new(r.max.x - 27.0, r.min.y + 6.0),
                        Vec2::splat(19.0),
                    );
                    let rr = Rect::from_min_size(
                        Pos2::new(r.max.x - 48.0, r.min.y + 6.0),
                        Vec2::splat(19.0),
                    );
                    let x_hot = ui.rect_contains_pointer(xr);
                    let r_hot = ui.rect_contains_pointer(rr) && !x_hot;
                    let p = ui.painter();
                    let fill = crate::anim::mix(PANEL, PANEL_RAISED, hot);
                    p.rect(
                        Rect::from_center_size(r.center(), r.size() * lift),
                        round(R_SM + 2.0),
                        if confirming {
                            crate::anim::mix(fill, BAD, 0.05)
                        } else {
                            fill
                        },
                        Stroke {
                            width: if confirming { 1.2 } else { 1.0 },
                            color: if confirming {
                                BAD
                            } else {
                                crate::anim::mix(BORDER_SOFT, BORDER, hot)
                            },
                        },
                    );
                    let tag = p.layout(format!("P{:02}", i + 1), f_tiny(), FAINT, f32::INFINITY);
                    p.galley(Pos2::new(r.min.x + 14.0, r.min.y + 9.0), tag, FAINT);
                    if confirming || x_hot {
                        p.circle_filled(
                            xr.center(),
                            9.5,
                            if confirming {
                                BAD
                            } else {
                                crate::anim::mix(PANEL, BAD, 0.10)
                            },
                        );
                    }
                    let xcolor = if confirming {
                        Color32::WHITE
                    } else if x_hot {
                        BAD
                    } else {
                        FAINT
                    };
                    let xg = p.layout("×".to_string(), FontId::proportional(15.0), xcolor, f32::INFINITY);
                    p.galley(
                        Pos2::new(
                            xr.center().x - xg.size().x * 0.5,
                            xr.center().y - xg.size().y * 0.5,
                        ),
                        xg,
                        xcolor,
                    );
                    if r_hot || confirming {
                        p.circle_filled(
                            rr.center(),
                            9.5,
                            if confirming {
                                crate::anim::mix(PANEL, BORDER, 0.5)
                            } else {
                                crate::anim::mix(PANEL, ACCENT, 0.08)
                            },
                        );
                    }
                    let rcolor = if confirming {
                        MUTED
                    } else if r_hot {
                        TEXT
                    } else {
                        FAINT
                    };
                    let rg = p.layout("改".to_string(), FontId::proportional(11.5), rcolor, f32::INFINITY);
                    p.galley(
                        Pos2::new(
                            rr.center().x - rg.size().x * 0.5,
                            rr.center().y - rg.size().y * 0.5,
                        ),
                        rg,
                        rcolor,
                    );
                    let nm = p.layout(
                        clip_name(name, 9),
                        FontId::proportional(14.5),
                        TEXT,
                        f32::INFINITY,
                    );
                    p.galley(Pos2::new(r.min.x + 14.0, r.min.y + 27.0), nm, TEXT);
                    if confirming {
                        let warn = p.layout("再点 × 删除".to_string(), f_tiny(), BAD, f32::INFINITY);
                        p.galley(Pos2::new(r.min.x + 14.0, r.min.y + 51.0), warn, BAD);
                    } else {
                        let ng = p.layout(note.clone(), f_tiny(), MUTED, tile_w - 24.0);
                        p.galley(Pos2::new(r.min.x + 14.0, r.min.y + 50.0), ng, MUTED);
                    }
                    let click = resp.interact_pointer_pos().filter(|_| resp.clicked());
                    let on_x = click.map(|pos| xr.contains(pos)).unwrap_or(false);
                    let on_r = click.map(|pos| rr.contains(pos)).unwrap_or(false);
                    if resp.clicked() {
                        if on_x {
                            if confirming {
                                action = Some(PresetAct::Delete(i));
                            } else {
                                del = Some((i, now));
                            }
                        } else if on_r {
                            action = Some(PresetAct::Rename(i));
                        } else if confirming {
                            del = None;
                        } else {
                            action = Some(PresetAct::Apply(i));
                        }
                    }
                }
                if total < crate::presets::MAX_PRESETS {
                    let r = Rect::from_min_size(
                        Pos2::new(row.min.x + (tile_w + GAP) * total as f32, row.min.y),
                        Vec2::new(tile_w, tile_h),
                    );
                    let resp = ui.interact(r, Id::new("preset_add"), Sense::click());
                    if resp.hovered() {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                    }
                    let hot = crate::anim::ease_on(ui, resp.id.with("hot"), resp.hovered(), 0.05);
                    let p = ui.painter();
                    p.rect(
                        r,
                        round(R_SM + 2.0),
                        crate::anim::mix(PANEL, ACCENT_SOFT, hot),
                        Stroke {
                            width: 1.0,
                            color: crate::anim::mix(BORDER_SOFT, ACCENT, hot * 0.45),
                        },
                    );
                    let g = p.layout(
                        "＋ 保存当前方案".to_string(),
                        FontId::proportional(14.5),
                        TEXT,
                        f32::INFINITY,
                    );
                    p.galley(
                        Pos2::new(r.center().x - g.size().x * 0.5, r.center().y - 18.0),
                        g,
                        TEXT,
                    );
                    let s = p.layout(
                        "把现在这组参数存下来".to_string(),
                        f_tiny(),
                        FAINT,
                        f32::INFINITY,
                    );
                    p.galley(
                        Pos2::new(r.center().x - s.size().x * 0.5, r.center().y + 4.0),
                        s,
                        FAINT,
                    );
                    if resp.clicked() {
                        action = Some(PresetAct::New);
                    }
                }
            }

            match action {
                Some(PresetAct::Apply(i)) => {
                    if i < app.presets.len() {
                        let settings = app.presets[i].settings.clone();
                        let name = app.presets[i].name.clone();
                        app.edit = settings;
                        app.dpi_sel = app
                            .edit
                            .active_index
                            .min(app.edit.slots.len().saturating_sub(1));
                        app.mark_dirty();
                        app.toast(format!("已载入「{}」并写入板载", name), now);
                    }
                    del = None;
                }
                Some(PresetAct::Delete(i)) => {
                    if i < app.presets.len() {
                        let p = app.presets.remove(i);
                        crate::presets::save(&app.presets);
                        app.toast(format!("已删除「{}」", p.name), now);
                    }
                    del = None;
                }
                Some(PresetAct::Rename(i)) => {
                    if let Some(p) = app.presets.get(i) {
                        naming = Some((Some(i), p.name.clone(), false));
                    }
                }
                Some(PresetAct::New) => {
                    naming = Some((None, String::new(), true));
                }
                None => {}
            }
        }

        app.preset_name = naming;
        app.preset_del = del;
    });
}

#[derive(Clone, Copy)]
enum PresetAct {
    Apply(usize),
    Delete(usize),
    Rename(usize),
    New,
}

fn preset_note(s: &crate::model::Settings) -> String {
    let dpi = s
        .slots
        .get(s.active_index)
        .or_else(|| s.slots.first())
        .map(|d| d.x)
        .unwrap_or(0);
    if s.slots.len() <= 1 {
        format!("单档 {} DPI · {}Hz", dpi, s.polling_hz)
    } else {
        format!("{} 档 · {} DPI · {}Hz", s.slots.len(), dpi, s.polling_hz)
    }
}

fn clip_name(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        name.to_string()
    } else {
        format!(
            "{}…",
            name.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    }
}

fn pill(p: &egui::Painter, rect: Rect, text: &str, fill: Color32, fg: Color32) {
    p.rect_filled(rect, round(R_XS), fill);
    let g = p.layout(
        text.to_string(),
        FontId::proportional(13.5),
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
}

/// 预设命名 / 改名那一行：输入框 + 保存/取消。返回 Some(true)=保存，Some(false)=取消。
fn preset_name_row(
    ui: &mut Ui,
    row: Rect,
    idx: Option<usize>,
    buf: &mut String,
) -> Option<bool> {
    let p = ui.painter();
    p.rect(row, round(R_SM + 2.0), PANEL_RAISED, Stroke::NONE);
    let label = p.layout(
        if idx.is_some() {
            "重命名方案"
        } else {
            "保存为方案"
        }
        .to_string(),
        f_tiny(),
        FAINT,
        f32::INFINITY,
    );
    p.galley(Pos2::new(row.min.x + 16.0, row.min.y + 11.0), label, FAINT);
    let tip = p.layout("回车保存 · Esc 取消".to_string(), f_tiny(), FAINT, f32::INFINITY);
    p.galley(
        Pos2::new(row.max.x - 16.0 - tip.size().x, row.min.y + 11.0),
        tip,
        FAINT,
    );

    let btn_w = 76.0;
    let right = row.max.x - 16.0;
    let cancel_r = Rect::from_min_size(
        Pos2::new(right - btn_w, row.min.y + 32.0),
        Vec2::new(btn_w, 32.0),
    );
    let save_r = Rect::from_min_size(
        Pos2::new(right - btn_w * 2.0 - 10.0, row.min.y + 32.0),
        Vec2::new(btn_w, 32.0),
    );
    let box_rect = Rect::from_min_max(
        Pos2::new(row.min.x + 16.0, row.min.y + 32.0),
        Pos2::new(save_r.min.x - 12.0, row.min.y + 64.0),
    );
    p.rect(
        box_rect,
        round(R_XS),
        PANEL,
        Stroke {
            width: 1.0,
            color: ACCENT,
        },
    );

    let id = Id::new("preset_name_edit");
    ui.memory_mut(|m| m.request_focus(id));
    ui.put(
        box_rect,
        egui::TextEdit::singleline(buf)
            .id(id)
            .frame(false)
            .font(FontId::proportional(14.5))
            .text_color(TEXT)
            .char_limit(crate::presets::MAX_NAME)
            .hint_text(
                egui::RichText::new("给方案起个名字")
                    .color(FAINT)
                    .size(13.0),
            )
            .margin(Vec2::new(11.0, 7.0)),
    );

    let save_resp = ui.interact(save_r, Id::new("preset_name_save"), Sense::click());
    let cancel_resp = ui.interact(cancel_r, Id::new("preset_name_cancel"), Sense::click());
    for r in [save_r, cancel_r] {
        if ui.rect_contains_pointer(r) {
            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
        }
    }
    let p = ui.painter();
    pill(
        p,
        save_r,
        "保存",
        if save_resp.hovered() { ACCENT_STRONG } else { ACCENT },
        Color32::WHITE,
    );
    pill(
        p,
        cancel_r,
        "取消",
        if cancel_resp.hovered() { BORDER } else { PANEL },
        TEXT,
    );

    let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
    if cancel_resp.clicked() || esc {
        return Some(false);
    }
    if (save_resp.clicked() || enter) && crate::presets::clean_name(buf).is_some() {
        return Some(true);
    }
    None
}

const POLL_HZ: [u16; 4] = [1000, 2000, 4000, 8000];

fn poll_index(hz: u16) -> usize {
    POLL_HZ.iter().position(|v| *v == hz).unwrap_or(0)
}

/// 在固定档位表里挪一格，越界一律返回 `None`。
///
/// 1.0.27 修：1.0.26 里是 `sel - 1` / `sel + 1` 直接当数组下标用，
/// 最低档点「−」会下溢成 `usize::MAX`、最高档点「+」会得到 `len`，
/// 结果都是 `index out of bounds` → 进程带走 `0xc0000409`。
fn step_pick(sel: usize, len: usize, dec: bool, inc: bool) -> Option<usize> {
    if sel >= len {
        return None;
    }
    match (dec, inc) {
        (true, false) => sel.checked_sub(1),
        (false, true) => sel.checked_add(1).filter(|n| *n < len),
        // 同一帧两下都算触发（长按连发 + 松开）就不动，宁可不响应也不越界
        _ => None,
    }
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
    // 24px 数字的字面高度比行高矮一点，紧贴着排会让「2」「0」的圆弧压到下一行
    ui.add_space(4.0);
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
    // 两个按钮都要照常跑一遍状态机（否则残留的按下状态会粘住），
    // 但到头的方向直接按 can_dec / can_inc 咬掉，灰掉的箭头点了不算数。
    let d = anim::hold_repeat(ui, &dec, 0.30, 0.028);
    let i = anim::hold_repeat(ui, &inc, 0.30, 0.028);
    (can_dec && d, can_inc && i)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_mode_cycles_inside_open_range() {
        let (lo, hi) = PerfMode::allowed_for_polling(1000);
        assert_eq!((lo, hi), (0, 5));
        assert_eq!(
            step_mode(Some(PerfMode::Supercore), lo, hi, 1),
            PerfMode::CompeteSupercore
        );
        assert_eq!(
            step_mode(Some(PerfMode::FierceCompete), lo, hi, 1),
            PerfMode::Office
        );
        assert_eq!(
            step_mode(Some(PerfMode::Office), lo, hi, -1),
            PerfMode::FierceCompete
        );
    }

    #[test]
    fn step_mode_respects_narrow_range() {
        let (lo, hi) = PerfMode::allowed_for_polling(125);
        assert_eq!((lo, hi), (0, 1));
        assert_eq!(
            step_mode(Some(PerfMode::Balanced), lo, hi, 1),
            PerfMode::Office
        );
        assert_eq!(
            step_mode(Some(PerfMode::Office), lo, hi, -1),
            PerfMode::Balanced
        );
    }

    #[test]
    fn step_mode_enters_range_when_current_is_outside() {
        let (lo, hi) = PerfMode::allowed_for_polling(8000);
        assert_eq!((lo, hi), (3, 5));
        // 8000Hz 下只能选 3..5：从低档位按「下一档」先落到 3，按「上一档」先落到 5
        assert_eq!(
            step_mode(Some(PerfMode::Office), lo, hi, 1),
            PerfMode::Supercore
        );
        assert_eq!(
            step_mode(Some(PerfMode::Office), lo, hi, -1),
            PerfMode::FierceCompete
        );
    }

    // —— 1.0.27 回归：概览「回报率 / 按键扫描率」步进器越界 ——

    #[test]
    fn step_pick_stops_at_lowest_slot() {
        // 1.0.26 就是在这一格 `0usize - 1` 下溢成 usize::MAX 崩的
        assert_eq!(step_pick(0, POLL_HZ.len(), true, false), None);
    }

    #[test]
    fn step_pick_stops_at_highest_slot() {
        let last = POLL_HZ.len() - 1;
        assert_eq!(step_pick(last, POLL_HZ.len(), false, true), None);
    }

    #[test]
    fn step_pick_moves_one_slot_inside_range() {
        assert_eq!(
            step_pick(0, POLL_HZ.len(), false, true).and_then(|n| POLL_HZ.get(n)),
            Some(&2000)
        );
        assert_eq!(
            step_pick(2, POLL_HZ.len(), false, true).and_then(|n| POLL_HZ.get(n)),
            Some(&8000)
        );
        assert_eq!(
            step_pick(1, POLL_HZ.len(), true, false).and_then(|n| POLL_HZ.get(n)),
            Some(&1000)
        );
        assert_eq!(
            step_pick(3, POLL_HZ.len(), true, false).and_then(|n| POLL_HZ.get(n)),
            Some(&4000)
        );
    }

    #[test]
    fn step_pick_ignores_out_of_range_and_conflicting_input() {
        // sel 本身越界、或者同一帧两个方向都算触发：都不返回下标
        assert_eq!(step_pick(POLL_HZ.len(), POLL_HZ.len(), true, false), None);
        assert_eq!(step_pick(usize::MAX, POLL_HZ.len(), false, true), None);
        assert_eq!(step_pick(0, POLL_HZ.len(), false, false), None);
        assert_eq!(step_pick(2, POLL_HZ.len(), true, true), None);
    }

    #[test]
    fn poll_index_always_returns_a_valid_slot() {
        for hz in [0u16, 125, 250, 500, 1000, 2000, 4000, 8000, 65535] {
            assert!(poll_index(hz) < POLL_HZ.len(), "hz={hz}");
        }
    }
}


