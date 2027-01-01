#![allow(dead_code)]
// 页面公用排版件：部分辅助函数暂未被引用
pub mod about;
pub mod dpi;
pub mod firmware;
pub mod mouse;
pub mod overview;
pub mod params;
pub mod perf;
pub mod remap;

use crate::anim as anim;
use crate::app::App;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, FontId, Id, Layout, Pos2, Rect, Sense, Ui, Vec2};

pub fn upper_spaced(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        out.push(ch);
        out.push('\u{2009}');
    }
    out.to_uppercase()
}

/// 页面标题区：eyebrow + h1 + 说明 + 右上角徽标
pub fn heading(
    _app: &mut App,
    ui: &mut Ui,
    width: f32,
    eyebrow_text: &str,
    title: &str,
    desc: &str,
    badge: Option<(&str, Tone)>,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 78.0), Sense::hover());
    let p = ui.painter();
    let eb = p.layout(
        upper_spaced(eyebrow_text),
        FontId::proportional(FS_EYEBROW),
        FAINT,
        f32::INFINITY,
    );
    p.galley(Pos2::new(rect.min.x, rect.min.y + 2.0), eb, FAINT);
    let t = p.layout(title.to_string(), f_h1(), TEXT, f32::INFINITY);
    p.galley(Pos2::new(rect.min.x, rect.min.y + 18.0), t, TEXT);
    let d = p.layout(desc.to_string(), f_small(), MUTED, (width - 280.0).max(220.0));
    p.galley(Pos2::new(rect.min.x, rect.min.y + 54.0), d, MUTED);
    if let Some((text, tone)) = badge {
        let (bg, fg) = tone_colors(tone);
        let g = p.layout(text.to_string(), f_tiny(), fg, f32::INFINITY);
        let pill = Rect::from_min_size(
            Pos2::new(rect.max.x - (g.size().x + 26.0), rect.min.y + 12.0),
            Vec2::new(g.size().x + 26.0, 26.0),
        );
        p.rect_filled(pill, round(999.0), bg);
        p.circle_filled(Pos2::new(pill.min.x + 12.0, pill.center().y), 3.0, fg);
        p.galley(
            Pos2::new(pill.min.x + 20.0, pill.center().y - g.size().y * 0.5),
            g,
            fg,
        );
    }
}

/// 两列：左侧占 frac，右侧占其余；回调拿到（ui, 该列宽度）
pub fn cols2(
    ui: &mut Ui,
    app: &mut App,
    width: f32,
    gap: f32,
    h: f32,
    frac: f32,
    left: impl FnOnce(&mut App, &mut Ui, f32),
    right: impl FnOnce(&mut App, &mut Ui, f32),
) {
    let width = if width.is_finite() { width.max(0.0) } else { 0.0 };
    let gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let lw = ((width - gap) * frac).round().max(0.0);
    let rw = (width - gap - lw).max(0.0);
    let lrect = Rect::from_min_size(rect.min, Vec2::new(lw, h));
    let rrect = Rect::from_min_size(
        Pos2::new(rect.min.x + lw + gap, rect.min.y),
        Vec2::new(rw, h),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(lrect)
            .layout(Layout::top_down(Align::Min)),
        |ui| left(app, ui, lw),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(rrect)
            .layout(Layout::top_down(Align::Min)),
        |ui| right(app, ui, rw),
    );
}


/// 两列（自适应高度）：左右两列各自自上而下排，卡片按内容撑高，最后把光标推到较高的一列
pub fn cols2_auto(
    ui: &mut Ui,
    app: &mut App,
    width: f32,
    gap: f32,
    frac: f32,
    left: impl FnOnce(&mut App, &mut Ui, f32),
    right: impl FnOnce(&mut App, &mut Ui, f32),
) {
    let width = if width.is_finite() { width.max(0.0) } else { 0.0 };
    let gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
    let start = ui.cursor().min;
    let lw = ((width - gap) * frac).round().max(0.0);
    let rw = (width - gap - lw).max(0.0);
    let mut bottom = start.y;
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_size(start, Vec2::new(lw, f32::INFINITY)))
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            left(app, ui, lw);
            bottom = bottom.max(ui.min_rect().max.y);
        },
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_size(
                Pos2::new(start.x + lw + gap, start.y),
                Vec2::new(rw, f32::INFINITY),
            ))
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            right(app, ui, rw);
            bottom = bottom.max(ui.min_rect().max.y);
        },
    );
    ui.advance_cursor_after_rect(Rect::from_min_max(
        start,
        Pos2::new(start.x + width, bottom),
    ));
}

/// 三等分列
pub fn cols3(
    ui: &mut Ui,
    width: f32,
    gap: f32,
    h: f32,
    mut each: impl FnMut(usize, &mut Ui, f32),
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let cw = ((width - gap * 2.0) / 3.0).round();
    for i in 0..3 {
        let x = rect.min.x + (cw + gap) * i as f32;
        let r = Rect::from_min_size(Pos2::new(x, rect.min.y), Vec2::new(cw, h));
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(r)
                .layout(Layout::top_down(Align::Min)),
            |ui| each(i, ui, cw),
        );
    }
}

/// 卡片内可用宽度
pub fn inner(cw: f32) -> f32 {
    let w = cw - CARD_PAD * 2.0;
    if w.is_finite() { w.max(0.0) } else { 0.0 }
}

/// 一组「标签 + 滑杆 + 数值」的行
pub fn slider_row(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    fmt: impl Fn(f32) -> String,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::hover());
    // 右侧「− 数值 +」：滑杆再灵敏也留一个逐格微调的入口
    let value_text = fmt(*value);
    let value_w = ui
        .painter()
        .layout(value_text.clone(), f_small(), TEXT, f32::INFINITY)
        .size()
        .x;
    let plus_rect = Rect::from_min_size(
        Pos2::new(rect.max.x - 22.0, rect.min.y + 2.0),
        Vec2::splat(22.0),
    );
    let minus_rect = Rect::from_min_size(
        Pos2::new(plus_rect.min.x - 26.0, rect.min.y + 2.0),
        Vec2::splat(22.0),
    );
    let value_pos = Pos2::new(
        minus_rect.min.x - 8.0 - value_w,
        rect.min.y + 4.0,
    );
    let minus_resp = ui.interact(minus_rect, Id::new((id, "minus")), Sense::click());
    let plus_resp = ui.interact(plus_rect, Id::new((id, "plus")), Sense::click());
    if minus_resp.hovered() || plus_resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
    }
    // 按下立刻走一步；按住 0.35s 后每 0.03s 连发，长距离调整不用狂点。
    if anim::hold_repeat(ui, &minus_resp, 0.35, 0.03) {
        *value = (*value - step).clamp(min, max);
    }
    if anim::hold_repeat(ui, &plus_resp, 0.35, 0.03) {
        *value = (*value + step).clamp(min, max);
    }
    let mh = anim::ease_on(ui, minus_resp.id.with("hov"), minus_resp.hovered(), 0.03);
    let ph = anim::ease_on(ui, plus_resp.id.with("hov"), plus_resp.hovered(), 0.03);
    let p = ui.painter();
    let lg = p.layout(label.to_string(), f_small(), MUTED, f32::INFINITY);
    p.galley(Pos2::new(rect.min.x, rect.min.y + 4.0), lg, MUTED);
    let vg = p.layout(value_text, f_small(), TEXT, f32::INFINITY);
    p.galley(value_pos, vg, TEXT);
    for (r, sym, hot) in [
        (minus_rect, "-", mh),
        (plus_rect, "+", ph),
    ] {
        p.rect_filled(
            r,
            round(7.0),
            anim::mix(PANEL_RAISED, accent_soft(40), hot),
        );
        let g = p.layout(sym.to_string(), f_small(), TEXT, f32::INFINITY);
        p.galley(
            Pos2::new(
                r.center().x - g.size().x * 0.5,
                r.center().y - g.size().y * 0.5,
            ),
            g,
            TEXT,
        );
    }
    slider(ui, id, value, min, max, step, width);
}

/// 开关行
pub fn switch_row(
    ui: &mut Ui,
    id: &str,
    label: &str,
    hint: &str,
    on: &mut bool,
    width: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::hover());
    let p = ui.painter();
    let lg = p.layout(label.to_string(), f_small(), TEXT, f32::INFINITY);
    p.galley(Pos2::new(rect.min.x, rect.min.y + 2.0), lg, TEXT);
    let hg = p.layout(hint.to_string(), f_tiny(), FAINT, width - 60.0);
    p.galley(Pos2::new(rect.min.x, rect.min.y + 21.0), hg, FAINT);
    let sw_rect = Rect::from_min_size(
        Pos2::new(rect.max.x - 44.0, rect.center().y - 12.0),
        Vec2::new(44.0, 24.0),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(sw_rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            switch(ui, id, on);
        },
    );
}

/// 小块可选项（chip）
pub fn chip(ui: &mut Ui, id: &str, label: &str, selected: bool, w: f32, h: f32) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let cid = Id::new(id);
    let resp = ui.interact(rect, cid, Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
    }
    let hov = anim::ease_on(ui, cid.with("hov"), resp.hovered(), 0.03);
    let p = ui.painter();
    let (bg, fg, border) = if selected {
        (accent_soft(26), ACCENT_STRONG, alpha(ACCENT, 120))
    } else {
        (
            anim::mix(PANEL, PANEL_RAISED, hov),
            anim::mix(MUTED, TEXT, hov),
            anim::mix(BORDER_SOFT, BORDER, hov),
        )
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
    let g = p.layout(label.to_string(), f_small(), fg, f32::INFINITY);
    p.galley(
        Pos2::new(
            rect.center().x - g.size().x * 0.5,
            rect.center().y - g.size().y * 0.5,
        ),
        g,
        fg,
    );
    resp.clicked()
}

/// 只读键值行
pub fn kv(ui: &mut Ui, width: f32, key: &str, value: &str) {
    kv_row(ui, width, key, value, TEXT);
}

pub fn spacer(ui: &mut Ui, h: f32) {
    ui.add_space(h);
}

pub fn note(ui: &mut Ui, width: f32, text: &str) {
    hint_box(ui, width, text, Tone::Neutral);
}

pub fn bool_text(v: bool) -> &'static str {
    if v {
        "开"
    } else {
        "关"
    }
}

pub fn dash(v: &str) -> String {
    if v.is_empty() {
        "—".to_string()
    } else {
        v.to_string()
    }
}

pub fn count_fmt(v: f32) -> String {
    format!("{:.0}", v)
}

pub fn float1(v: f32) -> String {
    format!("{:.1}", v)
}

pub fn pct(v: f32) -> String {
    format!("{:.0}%", v)
}

pub fn unused(_: &mut App, _: &mut Ui) {}
