use crate::app::App;
use crate::model::{preset_precision, polling_to_hz, PRESETS};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Layout, Pos2, Rect, Sense, Ui, Vec2};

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
                    "数据来自鼠标状态广播（输入报告 0x07，约 3 秒一帧）；插线时同步显示充电状态。",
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
                kv(ui, iw, "当前 DPI", &format!("{} / {}", dpi_x, dpi_y));
                kv(ui, iw, "回报率", &format!("{} Hz", polling));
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

    // ---------- 第二行：三张状态卡
    let h2h = 118.0;
    let values = [
        ("当前档位 DPI", format!("{}", dpi_x), "counts / inch"),
        ("回报率", format!("{}", polling), "Hz · 轮询"),
        ("按键扫描率", format!("{}", scan_hz), "Hz · 实验项"),
    ];
    cols3(ui, w, GAP, h2h, |i, ui, cw| {
        card(ui, Vec2::new(cw, h2h), |ui| {
            let iw = inner(cw);
            let (label, value, unit) = &values[i];
            stat(ui, label, value, unit);
            let _ = iw;
        });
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
            "点一下把整组参数灌进编辑区，再点顶栏「应用到鼠标」写入。写入前会逐项与当前板载值比对，只写差异。",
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
            p.rect(
                r,
                round(R_SM + 2.0),
                if resp.hovered() { PANEL_RAISED } else { PANEL },
                egui::Stroke {
                    width: 1.0,
                    color: if resp.hovered() { BORDER } else { BORDER_SOFT },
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
                app.toast(format!("已载入「{}」预设，点顶栏应用到鼠标", name), now);
            }
        }
    });

    let _ = preset_precision;
}


