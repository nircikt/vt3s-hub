use crate::app::App;
use crate::model::{PerfMode, POLLING_CODES, SCAN_CODES};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};

const RATES: [&str; 4] = ["1000 Hz", "2000 Hz", "4000 Hz", "8000 Hz"];
const HZ: [u16; 4] = [1000, 2000, 4000, 8000];
fn draw_mode_cards(ui: &mut Ui, app: &mut App, width: f32) {
    let n = 6usize;
    let gap = 8.0;
    let cw = ((width - gap * (n as f32 - 1.0)) / n as f32).floor();
    let ch = 80.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, ch), Sense::hover());
    let (lo, hi) = PerfMode::allowed_for_polling(app.edit.polling_hz);
    let active_blob = app.snap.as_ref().map(|s| s.performance_blob);
    let mut chosen: Option<PerfMode> = None;
    for (i, mode) in PerfMode::ALL.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(rect.min.x + i as f32 * (cw + gap), rect.min.y),
            Vec2::new(cw, ch),
        );
        let code = *mode as u8;
        let allowed = code >= lo && code <= hi;
        let is_edit = app.edit.performance_blob[0] == code;
        let is_board = active_blob.map(|b| b[0] == code).unwrap_or(false);
        let resp = ui.interact(cell, egui::Id::new(("perfmode", code)), Sense::click());
        if allowed && resp.clicked() {
            chosen = Some(*mode);
        }
        let bg = if let Some(b) = active_blob {
            if b[0] == code {
                Color32::from_rgb(0x2f, 0x6b, 0xff)
            } else if is_edit {
                Color32::from_rgb(0xe6, 0xee, 0xff)
            } else {
                Color32::from_rgb(0xf7, 0xf8, 0xfa)
            }
        } else if is_edit {
            Color32::from_rgb(0xe6, 0xee, 0xff)
        } else {
            Color32::from_rgb(0xf7, 0xf8, 0xfa)
        };
        let fg = if is_board {
            Color32::WHITE
        } else if allowed {
            TEXT
        } else {
            FAINT
        };
        let sub_fg = if is_board {
            Color32::from_rgba_unmultiplied(255, 255, 255, 210)
        } else if allowed {
            MUTED
        } else {
            FAINT
        };
        ui.painter()
            .rect_filled(cell, crate::theme::round(12.0), bg);
        if is_edit && !is_board {
            ui.painter().rect_stroke(
                cell,
                crate::theme::round(12.0),
                Stroke::new(1.5_f32, Color32::from_rgb(0x2f, 0x6b, 0xff)),
            );
        }
        let name = mode.name();
        let en = mode.en();
        let g1 = ui.painter().layout(name.to_string(), crate::theme::f_tiny(), fg, cw - 14.0);
        let g2 = ui.painter().layout(en.to_string(), crate::theme::f_tiny(), sub_fg, cw - 14.0);
        let g3 = ui.painter().layout(
            mode.detail().to_string(),
            crate::theme::f_tiny(),
            sub_fg,
            cw - 14.0,
        );
        ui.painter().galley(Pos2::new(cell.min.x + 7.0, cell.min.y + 7.0), g1, fg);
        ui.painter().galley(Pos2::new(cell.min.x + 7.0, cell.min.y + 28.0), g2, sub_fg);
        ui.painter().galley(Pos2::new(cell.min.x + 7.0, cell.min.y + 48.0), g3, sub_fg);
        if allowed && resp.hovered() {
            ui.output_mut(|o| o.cursor_icon = eframe::egui::CursorIcon::PointingHand);
        }
    }
    if let Some(mode) = chosen {
        if let Err(msg) = app.edit.apply_perf_mode(mode) {
            app.toast(msg, ui.ctx().input(|i| i.time));
        } else {
            app.mark_dirty();
        }
    }
}

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "performance",
        "性能",
        "回报率、按键扫描率与按键防抖 —— 影响跟手程度和丢帧的全部开关。",
        Some((
            if connected { "板载已连接" } else { "未连接" },
            if connected { Tone::Ok } else { Tone::Bad },
        )),
    );
    ui.add_space(14.0);

    // ---------- 官方性能模式（火力 / 狂暴竞技 / 超核 / 均衡 / 办公）
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        card_head(ui, iw, "性能模式", "0xDC[0] · 官方 6 档");
        ui.add_space(6.0);
        para(
            ui,
            "与官方 A HUB 一致：火力模式对应「High Performance」，狂暴竞技 / 竞技超核为有线高档；选择模式会同步写入 0xDC[0] 与按键扫描率。灰掉的档位表示当前回报率不支持。",
            f_tiny(),
            FAINT,
            iw,
        );
        ui.add_space(10.0);
        draw_mode_cards(ui, app, iw);
        ui.add_space(8.0);
        let (lo, hi) = PerfMode::allowed_for_polling(app.edit.polling_hz);
        para(
            ui,
            &format!("当前回报率 {} Hz，可用性能模式 {}..{}；切换回报率后不合限制的档位会自动收敛。", app.edit.polling_hz, lo, hi),
            f_tiny(),
            MUTED,
            iw,
        );
    });
    ui.add_space(GAP);

    // ---------- 回报率
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        card_head(ui, iw, "回报率 · 轮询率", "寄存器 0x80");
        ui.add_space(2.0);
        para(
            ui,
            "1000Hz 是接收器默认稳定档。2000/4000 需要接收器固件支持，8000 只有有线直连才跑得住 —— 掉帧时先往下降一档。",
            f_tiny(),
            FAINT,
            iw,
        );
        ui.add_space(12.0);
        let mut sel = HZ
            .iter()
            .position(|hz| *hz == app.edit.polling_hz)
            .unwrap_or(0);
        if segmented(ui, "polling", &RATES, &mut sel, (iw * 0.6).min(520.0)) {
            app.edit.polling_hz = HZ[sel];
            app.mark_dirty();
        }
        ui.add_space(8.0);
        let code = POLLING_CODES
            .iter()
            .find(|(_, hz)| *hz == app.edit.polling_hz)
            .map(|(c, _)| *c)
            .unwrap_or(0);
        tinted(ui, &format!("写入值 0x{:02X}", code), FAINT);
    });
    ui.add_space(GAP);

    // ---------- 按键扫描率（本次新增）
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        ui.horizontal(|ui| {
            card_head(ui, iw - 90.0, "按键扫描率", "寄存器 0x81");
            ui.add_space(6.0);
            badge(ui, "本次新增", Tone::Accent);
        });
        ui.add_space(2.0);
        para(
            ui,
            "官方 A HUB 的界面里没有这一项，但固件已经消费 0x81 这个字节（真机可读可写、回读一致）。按键扫描率决定机械触点的采样频率：调高更跟手，也更费电。",
            f_tiny(),
            FAINT,
            iw,
        );
        ui.add_space(12.0);
        let mut sel = HZ
            .iter()
            .position(|hz| *hz == app.edit.key_scan_hz)
            .unwrap_or(0);
        if segmented(ui, "scan", &RATES, &mut sel, (iw * 0.6).min(520.0)) {
            app.edit.key_scan_hz = HZ[sel];
            app.mark_dirty();
        }
        ui.add_space(8.0);
        let code = SCAN_CODES
            .iter()
            .find(|(_, hz)| *hz == app.edit.key_scan_hz)
            .map(|(c, _)| *c)
            .unwrap_or(3);
        tinted(
            ui,
            &format!(
                "写入值 0x{:02X} · 当前板载 0x{:02X}",
                code,
                app.snap.as_ref().map(|s| s.key_scan_rate).unwrap_or(0)
            ),
            FAINT,
        );
    });
    ui.add_space(GAP);

    // ---------- 按键防抖延迟（按下去抖 + 抬起去抖，同一张卡两个页签）
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        card_head(ui, iw, "按键防抖延迟(ms)", "寄存器 0xC0 / 0xC1");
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
            "按键防抖与抬起延迟都写在板载 0xC0 / 0xC1 两个字节里，和回报率、扫描率一起由「应用到鼠标」一次写入。",
        );
    });
    ui.add_space(GAP);

    // ---------- 性能块（只读）
    card_auto(ui, w, |ui| {
        let iw = inner(w);
        card_head(ui, iw, "性能块", "0xDC · 7 字节");
        ui.add_space(8.0);
        let blob = app
            .snap
            .as_ref()
            .map(|s| s.performance_blob)
            .unwrap_or(app.edit.performance_blob);
        let text = blob
            .iter()
            .map(|b| format!("{:02X}", b))
            .collect::<Vec<_>>()
            .join(" ");
        tinted(ui, &text, TEXT);
        ui.add_space(8.0);
        para(
            ui,
            "这块是固件内部的引擎调参快照，官方 UI 不暴露语义。这里只显示、不编辑：没有可靠语义的字节不硬塞给用户。",
            f_tiny(),
            FAINT,
            iw,
        );
        ui.add_space(8.0);
        rule(ui, iw);
        kv(
            ui,
            iw,
            "板载回报率",
            &format!(
                "{} Hz",
                app.snap
                    .as_ref()
                    .map(|s| crate::model::polling_to_hz(s.polling_code))
                    .unwrap_or(0)
            ),
        );
        kv(
            ui,
            iw,
            "板载扫描率",
            &format!(
                "{} Hz",
                app.snap
                    .as_ref()
                    .and_then(|s| SCAN_CODES
                        .iter()
                        .find(|(c, _)| *c == s.key_scan_rate)
                        .map(|(_, hz)| *hz))
                    .unwrap_or(0)
            ),
        );
    });
}
