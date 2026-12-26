#![allow(dead_code)]
// 组件库：部分控件为后续页面预留
//! 自绘控件库 —— 对齐 dh-audio-center 的卡片/胶囊/滑杆/开关视觉。
use crate::theme::*;
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Id, Layout, Pos2, Rect, Response, Sense,
    Stroke, Ui, Vec2,
};

// ---------------------------------------------------------------- 图标
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Grid,
    Sliders,
    Target,
    Gauge,
    Mouse,
    Keys,
    Wrench,
    Wave,
    Info,
    Refresh,
    Download,
    Power,
    Angle,
    Layers,
    Clock,
    Bolt,
    Chip,
    Close,
    Min,
}

/// 24×24 网格上手绘的线性图标，stroke 1.7px，圆头。
pub fn icon(p: &egui::Painter, rect: Rect, kind: Icon, color: Color32) {
    let s = rect.width().min(rect.height()) / 24.0;
    let o = rect.min;
    let q = |x: f32, y: f32| Pos2::new(o.x + x * s, o.y + y * s);
    let st = Stroke {
        width: 1.7 * s,
        color,
    };
    let line = |a: (f32, f32), b: (f32, f32)| p.line_segment([q(a.0, a.1), q(b.0, b.1)], st);
    let poly = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|(x, y)| q(*x, *y)).collect();
        p.add(egui::Shape::line(v, st));
    };
    let circle = |cx: f32, cy: f32, r: f32| {
        p.circle_stroke(q(cx, cy), r * s, st);
    };
    match kind {
        Icon::Grid => {
            for (x, y) in [(4.0, 4.0), (14.0, 4.0), (4.0, 14.0), (14.0, 14.0)] {
                p.rect_stroke(
                    Rect::from_min_size(q(x, y), Vec2::splat(6.0 * s)),
                    egui::Rounding::same(1.5 * s),
                    st,
                );
            }
        }
        Icon::Sliders => {
            line((4.0, 7.0), (9.0, 7.0));
            line((13.0, 7.0), (20.0, 7.0));
            line((4.0, 12.0), (14.0, 12.0));
            line((18.0, 12.0), (20.0, 12.0));
            line((4.0, 17.0), (6.0, 17.0));
            line((10.0, 17.0), (20.0, 17.0));
            circle(11.0, 7.0, 2.0);
            circle(16.0, 12.0, 2.0);
            circle(8.0, 17.0, 2.0);
        }
        Icon::Target => {
            circle(12.0, 12.0, 8.0);
            circle(12.0, 12.0, 3.4);
            line((12.0, 1.5), (12.0, 4.5));
            line((12.0, 19.5), (12.0, 22.5));
            line((1.5, 12.0), (4.5, 12.0));
            line((19.5, 12.0), (22.5, 12.0));
        }
        Icon::Gauge => {
            poly(&[(3.5, 16.5), (6.0, 11.0), (9.0, 13.5), (12.0, 6.0), (15.0, 11.5), (18.0, 9.0), (20.5, 16.5)]);
            line((3.0, 18.5), (21.0, 18.5));
        }
        Icon::Mouse => {
            let r = Rect::from_min_max(q(7.0, 2.5), q(17.0, 21.5));
            p.rect_stroke(r, egui::Rounding::same(5.0 * s), st);
            line((12.0, 3.0), (12.0, 10.0));
            line((7.6, 10.0), (16.4, 10.0));
            p.circle_filled(q(12.0, 7.4), 1.15 * s, color);
        }
        Icon::Keys => {
            for y in [7.0, 12.0, 17.0] {
                for x in [4.5, 9.5, 14.5, 19.0] {
                    p.circle_stroke(q(x, y), 1.6 * s, st);
                }
            }
        }
        Icon::Wrench => {
            poly(&[(15.0, 4.0), (18.5, 5.0), (19.5, 8.5), (13.0, 15.0)]);
            poly(&[(6.5, 20.0), (13.0, 15.0)]);
            circle(6.0, 17.5, 3.2);
        }
        Icon::Wave => {
            poly(&[(3.0, 12.0), (6.0, 12.0), (8.0, 6.0), (11.0, 18.0), (14.0, 9.5), (17.0, 14.0), (21.0, 14.0)]);
        }
        Icon::Info => {
            circle(12.0, 12.0, 9.0);
            line((12.0, 11.0), (12.0, 16.5));
            p.circle_filled(q(12.0, 8.0), 1.1 * s, color);
        }
        Icon::Refresh => {
            poly(&[(19.5, 8.0), (19.5, 4.0), (15.5, 4.0)]);
            p.add(egui::Shape::line(
                (0..=18)
                    .map(|i| {
                        let a = -0.6 + i as f32 / 18.0 * 4.9;
                        q(12.0 + 7.6 * a.cos(), 12.0 + 7.6 * a.sin())
                    })
                    .collect(),
                st,
            ));
        }
        Icon::Download => {
            line((12.0, 3.5), (12.0, 15.0));
            poly(&[(7.0, 10.5), (12.0, 15.5), (17.0, 10.5)]);
            line((5.0, 20.0), (19.0, 20.0));
        }
        Icon::Power => {
            p.circle_stroke(q(12.0, 13.0), 7.4 * s, st);
            line((12.0, 3.0), (12.0, 11.5));
        }
        Icon::Angle => {
            line((4.0, 19.0), (20.0, 19.0));
            line((4.0, 19.0), (19.0, 6.0));
            p.add(egui::Shape::line(
                (0..=10)
                    .map(|i| {
                        let a = -i as f32 / 10.0 * 0.72;
                        q(4.0 + 11.0 * a.cos(), 19.0 + 11.0 * a.sin())
                    })
                    .collect(),
                Stroke {
                    width: 1.2 * s,
                    color: alpha(color, 120),
                },
            ));
        }
        Icon::Layers => {
            poly(&[(12.0, 3.5), (20.0, 8.0), (12.0, 12.5), (4.0, 8.0), (12.0, 3.5)]);
            poly(&[(4.0, 12.5), (12.0, 17.0), (20.0, 12.5)]);
            poly(&[(4.0, 17.0), (12.0, 21.0), (20.0, 17.0)]);
        }
        Icon::Clock => {
            circle(12.0, 13.0, 8.0);
            line((12.0, 9.0), (12.0, 13.5));
            line((12.0, 13.5), (15.0, 15.5));
            line((9.0, 2.5), (15.0, 2.5));
        }
        Icon::Bolt => {
            poly(&[(13.5, 2.5), (6.5, 13.5), (11.5, 13.5), (10.0, 21.5), (17.5, 10.5), (12.5, 10.5), (13.5, 2.5)]);
        }
        Icon::Chip => {
            p.rect_stroke(
                Rect::from_min_max(q(6.0, 6.0), q(18.0, 18.0)),
                egui::Rounding::same(2.5 * s),
                st,
            );
            for v in [9.0, 12.0, 15.0] {
                line((v, 2.5), (v, 5.5));
                line((v, 18.5), (v, 21.5));
                line((2.5, v), (5.5, v));
                line((18.5, v), (21.5, v));
            }
        }
        Icon::Close => {
            line((6.0, 6.0), (18.0, 18.0));
            line((18.0, 6.0), (6.0, 18.0));
        }
        Icon::Min => {
            line((5.0, 12.0), (19.0, 12.0));
        }
    }
}

// ---------------------------------------------------------------- 卡片
pub fn paint_card(p: &egui::Painter, rect: Rect) {
    // 生效主题里卡片无边框无阴影，靠白色浮在 #f4f4f5 底色上分层
    p.rect_filled(rect, round(R_CARD), PANEL);
}

pub fn paint_raised(p: &egui::Painter, rect: Rect, fill: Color32) {
    p.rect_filled(rect, round(R_SM), fill);
}

/// 固定尺寸卡片：外框 + 内部自上而下的内容区（内边距 22）。
pub fn card(ui: &mut Ui, size: Vec2, add: impl FnOnce(&mut Ui)) -> Rect {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    paint_card(ui.painter(), rect);
    let inner = rect.shrink2(Vec2::new(CARD_PAD, CARD_PAD));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(inner.intersect(ui.clip_rect()));
            add(ui);
        },
    );
    rect
}

/// 不开新行、在当前光标处画一张卡片，返回响应（用于整卡点击）。
pub fn card_hit(ui: &mut Ui, rect: Rect, id: impl std::hash::Hash) -> Response {
    let r = ui.interact(rect, Id::new(id), Sense::click());
    if r.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    r
}

// ---------------------------------------------------------------- 文本
pub fn eyebrow(ui: &mut Ui, text: &str) {
    let font = FontId::proportional(FS_EYEBROW);
    let galley = ui.painter().layout(spaced(text), font, FAINT, f32::INFINITY);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, FAINT);
}

/// 站点 .eyebrow 是 letter-spacing: .14em + uppercase，这里手工插窄空格近似。
fn spaced(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        out.push(ch);
        out.push('\u{2009}');
    }
    out.to_uppercase()
}

pub fn h1(ui: &mut Ui, text: &str) {
    let color = TEXT;
    let galley = ui.painter().layout(text.to_owned(), f_h1(), color, f32::INFINITY);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, color);
}

pub fn h2(ui: &mut Ui, text: &str) {
    let galley = ui.painter().layout(text.to_owned(), f_h2(), TEXT, f32::INFINITY);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, TEXT);
}

pub fn body(ui: &mut Ui, text: &str) {
    let galley = ui.painter().layout(text.to_owned(), f_body(), TEXT, f32::INFINITY);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, TEXT);
}

pub fn muted(ui: &mut Ui, text: &str) {
    let galley = ui.painter().layout(text.to_owned(), f_small(), MUTED, f32::INFINITY);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, MUTED);
}

pub fn tinted(ui: &mut Ui, text: &str, color: Color32) {
    let galley = ui.painter().layout(text.to_owned(), f_small(), color, f32::INFINITY);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, color);
}

/// 在给定宽度内换行排一段文字，返回占用高度。
pub fn para(ui: &mut Ui, text: &str, font: FontId, color: Color32, width: f32) -> f32 {
    let galley = ui.painter().layout(text.to_owned(), font, color, width);
    let h = galley.size().y;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    ui.painter().galley(rect.min, galley, color);
    h
}

// ---------------------------------------------------------------- 徽标 / 状态点
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Ok,
    Warn,
    Bad,
}

pub fn tone_colors(tone: Tone) -> (Color32, Color32) {
    match tone {
        Tone::Neutral => (PANEL_RAISED, MUTED),
        Tone::Accent => (accent_soft(30), ACCENT_STRONG),
        Tone::Ok => (Color32::from_rgb(0xe9, 0xf6, 0xef), Color32::from_rgb(0x1f, 0x86, 0x54)),
        Tone::Warn => (Color32::from_rgb(0xfd, 0xf3, 0xe3), Color32::from_rgb(0xa9, 0x6a, 0x0e)),
        Tone::Bad => (Color32::from_rgb(0xfd, 0xec, 0xec), Color32::from_rgb(0xb3, 0x2b, 0x2b)),
    }
}

pub fn badge(ui: &mut Ui, text: &str, tone: Tone) -> Rect {
    let (bg, fg) = tone_colors(tone);
    let font = f_tiny();
    let galley = ui.painter().layout(text.to_owned(), font, fg, f32::INFINITY);
    let size = Vec2::new(galley.size().x + 22.0, galley.size().y + 10.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, round(999.0), bg);
    // 状态圆点
    let dot_c = Pos2::new(rect.min.x + 11.0, rect.center().y);
    ui.painter().circle_filled(dot_c, 3.0, fg);
    let text_pos = Pos2::new(rect.min.x + 18.0, rect.center().y - galley.size().y * 0.5);
    ui.painter().galley(text_pos, galley, fg);
    rect
}

pub fn dot(ui: &mut Ui, color: Color32, d: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(d + 2.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), d * 0.5, color);
}

// ---------------------------------------------------------------- 开关
pub fn switch(ui: &mut Ui, id: impl std::hash::Hash, on: &mut bool) -> Response {
    let size = Vec2::new(44.0, 24.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let resp = ui.interact(rect, Id::new(id), Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *on = !*on;
    }
    let p = ui.painter();
    let bg = if *on { ACCENT } else { SWITCH_OFF };
    p.rect_filled(rect, round(999.0), bg);
    let r = 9.5;
    let cx = if *on { rect.max.x - 3.0 - r } else { rect.min.x + 3.0 + r };
    p.circle_filled(Pos2::new(cx, rect.center().y), r, Color32::WHITE);
    resp
}

// ---------------------------------------------------------------- 滑杆
pub struct SliderOut {
    pub response: Response,
    pub changed: bool,
}

/// 站点风格滑杆：4px 轨道 + 橙色已选段 + 18px 白色圆把手（带描边 + 阴影）。
pub fn slider(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    value: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
) -> SliderOut {
    let h = 26.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let rid = Id::new(id);
    let resp = ui.interact(
        Rect::from_min_size(rect.min, Vec2::new(width, h)),
        rid,
        Sense::click_and_drag(),
    );
    if resp.hovered() || resp.dragged() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    let mut changed = false;
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - rect.min.x) / width).clamp(0.0, 1.0);
            let raw = min + t * (max - min);
            let snapped = if step > 0.0 {
                (raw / step).round() * step
            } else {
                raw
            };
            let clamped = snapped.clamp(min, max);
            if (clamped - *value).abs() > f32::EPSILON {
                *value = clamped;
                changed = true;
            }
        }
    }
    let p = ui.painter();
    let track = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.center().y),
        Vec2::new(width, 6.0),
    );
    p.rect_filled(track, round(3.0), TRACK);
    let t = (( *value - min) / (max - min)).clamp(0.0, 1.0);
    let hx = rect.min.x + t * width;
    if t > 0.001 {
        let fill = Rect::from_min_max(track.min, Pos2::new(hx, track.max.y));
        p.rect_filled(fill, round(3.0), ACCENT);
    }
    let center = Pos2::new(hx, rect.center().y);
    p.circle_filled(center, 10.0, Color32::WHITE);
    p.circle_stroke(
        center,
        10.0,
        Stroke {
            width: 1.2,
            color: if resp.hovered() || resp.dragged() {
                ACCENT
            } else {
                BORDER
            },
        },
    );
    if resp.hovered() || resp.dragged() {
        p.circle_filled(center, 4.0, ACCENT);
    }
    SliderOut {
        response: resp,
        changed,
    }
}

// ---------------------------------------------------------------- 分段控件
pub fn segmented(
    ui: &mut Ui,
    id: &str,
    items: &[&str],
    sel: &mut usize,
    width: f32,
) -> bool {
    let h = 34.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, round(999.0), ACCENT_SOFT);
    let n = items.len().max(1);
    let seg_w = (width - 6.0) / n as f32;
    let mut changed = false;
    for (i, label) in items.iter().enumerate() {
        let seg = Rect::from_min_size(
            Pos2::new(rect.min.x + 3.0 + seg_w * i as f32, rect.min.y + 3.0),
            Vec2::new(seg_w, h - 6.0),
        );
        let resp = ui.interact(seg, Id::new((id, i)), Sense::click());
        if resp.hovered() {
            ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
        }
        if resp.clicked() && *sel != i {
            *sel = i;
            changed = true;
        }
        let on = *sel == i;
        if on {
            ui.painter().rect_filled(seg, round(999.0), Color32::WHITE);
        }
        let color = if on { TEXT } else { MUTED };
        let galley =
            ui.painter()
                .layout(label.to_string(), f_small(), color, f32::INFINITY);
        ui.painter().galley(
            Pos2::new(
                seg.center().x - galley.size().x * 0.5,
                seg.center().y - galley.size().y * 0.5,
            ),
            galley,
            color,
        );
    }
    changed
}

// ---------------------------------------------------------------- 按钮
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Btn {
    Primary,
    Ghost,
    Soft,
}

pub fn button(ui: &mut Ui, id: &str, label: &str, kind: Btn, width: f32) -> Response {
    let h = 34.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let resp = ui.interact(rect, Id::new(id), Sense::click());
    let enabled = ui.is_enabled();
    if resp.hovered() && enabled {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    let enabled = ui.is_enabled();
    let (bg, fg, border) = match kind {
        Btn::Primary => {
            let c = if !enabled {
                SWITCH_OFF
            } else if resp.hovered() {
                ACCENT_STRONG
            } else {
                ACCENT
            };
            (c, if enabled { Color32::WHITE } else { FAINT }, c)
        }
        Btn::Ghost => (
            Color32::WHITE,
            TEXT,
            if resp.hovered() { BORDER } else { BORDER_SOFT },
        ),
        Btn::Soft => (
            if resp.hovered() { PANEL_RAISED } else { Color32::WHITE },
            MUTED,
            BORDER_SOFT,
        ),
    };
    let p = ui.painter();
    let _ = border;
    p.rect(rect, round(999.0), bg, Stroke::NONE);
    let galley = p.layout(label.to_string(), f_small(), fg, f32::INFINITY);
    p.galley(
        Pos2::new(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        fg,
    );
    resp
}

/// 图标按钮（顶栏圆钮）
pub fn icon_button(ui: &mut Ui, id: &str, kind: Icon, size: f32) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let resp = ui.interact(rect, Id::new(id), Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
        ui.painter().circle_filled(rect.center(), size * 0.5, PANEL_RAISED);
    }
    let ir = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.46));
    icon(ui.painter(), ir, kind, MUTED);
    resp
}

/// 侧栏导航项：40 高、圆角 12、激活态浅灰底 + 左侧 3px 橙色指示条。
pub fn nav_item(ui: &mut Ui, id: &str, kind: Icon, label: &str, active: bool, width: f32) -> Response {
    let h = 40.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let resp = ui.interact(rect, Id::new(id), Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    let p = ui.painter();
    if active {
        p.rect_filled(rect, round(R_SM - 2.0), ACCENT_SOFT);
        p.circle_filled(Pos2::new(rect.max.x - 15.0, rect.center().y), 3.0, ACCENT);
    } else if resp.hovered() {
        p.rect_filled(rect, round(R_SM - 2.0), PANEL_RAISED);
    }
    let ink = if active { TEXT } else { MUTED };
    let ir = Rect::from_min_size(
        Pos2::new(rect.min.x + 12.0, rect.center().y - 9.0),
        Vec2::splat(18.0),
    );
    icon(p, ir, kind, ink);
    let galley = p.layout(label.to_string(), f_small(), ink, f32::INFINITY);
    p.galley(
        Pos2::new(ir.max.x + 11.0, rect.center().y - galley.size().y * 0.5),
        galley,
        ink,
    );
    resp
}

// ---------------------------------------------------------------- 数据展示
/// 大号数字 + 单位 + 说明（对应站点 .stat 卡片）
pub fn stat(ui: &mut Ui, label: &str, value: &str, unit: &str) {
    let galley = ui
        .painter()
        .layout(label.to_owned(), f_tiny(), FAINT, f32::INFINITY);
    let (lrect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(lrect.min, galley, FAINT);
    ui.add_space(6.0);
    let big = FontId::proportional(24.0);
    let vg = ui.painter().layout(value.to_owned(), big, TEXT, f32::INFINITY);
    let (vrect, _) = ui.allocate_exact_size(vg.size(), Sense::hover());
    ui.painter().galley(vrect.min, vg, TEXT);
    if !unit.is_empty() {
        let ug = ui
            .painter()
            .layout(unit.to_owned(), f_tiny(), FAINT, f32::INFINITY);
        ui.painter()
            .galley(Pos2::new(vrect.min.x, vrect.max.y + 2.0), ug, FAINT);
    }
}

/// 左标签 + 右数值的一行（对应站点 .row）
pub fn kv_row(ui: &mut Ui, width: f32, key: &str, value: &str, value_color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
    let p = ui.painter();
    let kg = p.layout(key.to_owned(), f_small(), MUTED, f32::INFINITY);
    p.galley(Pos2::new(rect.min.x, rect.center().y - kg.size().y * 0.5), kg, MUTED);
    let vg = p.layout(value.to_owned(), f_small(), value_color, f32::INFINITY);
    p.galley(
        Pos2::new(
            rect.max.x - vg.size().x,
            rect.center().y - vg.size().y * 0.5,
        ),
        vg,
        value_color,
    );
}

/// 1px 分隔线
pub fn rule(ui: &mut Ui, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 9.0), Sense::hover());
    ui.painter().line_segment(
        [
            Pos2::new(rect.min.x, rect.center().y),
            Pos2::new(rect.max.x, rect.center().y),
        ],
        Stroke {
            width: 1.0,
            color: BORDER_SOFT,
        },
    );
}

/// 圆形仪表（电量 / 强度）
pub fn dial(
    ui: &mut Ui,
    size: f32,
    fraction: f32,
    main: &str,
    sub: &str,
    color: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let r = size * 0.5 - 8.0;
    p.circle_stroke(
        c,
        r,
        Stroke {
            width: 9.0,
            color: TRACK,
        },
    );
    let steps = 96;
    let start = -std::f32::consts::FRAC_PI_2;
    let sweep = std::f32::consts::TAU * fraction.clamp(0.0, 1.0);
    let pts: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let a = start + sweep * i as f32 / steps as f32;
            Pos2::new(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect();
    if pts.len() > 2 {
        p.add(egui::Shape::line(
            pts,
            Stroke {
                width: 9.0,
                color,
            },
        ));
    }
    let mg = p.layout(main.to_owned(), FontId::proportional(30.0), TEXT, f32::INFINITY);
    p.galley(
        Pos2::new(c.x - mg.size().x * 0.5, c.y - mg.size().y * 0.62),
        mg.clone(),
        TEXT,
    );
    if !sub.is_empty() {
        let sg = p.layout(sub.to_owned(), f_tiny(), FAINT, f32::INFINITY);
        p.galley(
            Pos2::new(c.x - sg.size().x * 0.5, c.y + mg.size().y * 0.42),
            sg,
            FAINT,
        );
    }
}

/// 顶部小标题 + 右侧说明的组合（卡片头部）
pub fn card_head(ui: &mut Ui, width: f32, title: &str, right: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
    let p = ui.painter();
    let tg = p.layout(title.to_owned(), FontId::proportional(15.0), TEXT, f32::INFINITY);
    p.galley(Pos2::new(rect.min.x, rect.center().y - tg.size().y * 0.5), tg, TEXT);
    if !right.is_empty() {
        let rg = p.layout(right.to_owned(), f_tiny(), FAINT, f32::INFINITY);
        p.galley(
            Pos2::new(
                rect.max.x - rg.size().x,
                rect.center().y - rg.size().y * 0.5,
            ),
            rg,
            FAINT,
        );
    }
}

/// 简单的行容器：返回 (rect, 内部 ui 用 scope 包一层)
pub fn row(ui: &mut Ui, height: f32, add: impl FnOnce(&mut Ui)) -> Rect {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| add(ui),
    );
    rect
}

/// 十字准星式的鼠标示意图（虚拟偏移页复用主页鼠标线条）
pub fn mouse_outline(p: &egui::Painter, rect: Rect, accent: Color32, offset: Vec2) {
    let w = rect.width() * 0.52;
    let h = rect.height() * 0.86;
    let body = Rect::from_center_size(rect.center(), Vec2::new(w, h));
    p.rect(
        body,
        egui::Rounding {
            nw: w * 0.5,
            ne: w * 0.5,
            sw: w * 0.42,
            se: w * 0.42,
        },
        Color32::WHITE,
        Stroke {
            width: 1.4,
            color: BORDER,
        },
    );
    // 左右键分割 + 滚轮
    let split_y = body.min.y + h * 0.34;
    p.line_segment(
        [Pos2::new(body.min.x, split_y), Pos2::new(body.max.x, split_y)],
        Stroke {
            width: 1.0,
            color: BORDER,
        },
    );
    p.line_segment(
        [
            Pos2::new(body.center().x, body.min.y),
            Pos2::new(body.center().x, split_y),
        ],
        Stroke {
            width: 1.0,
            color: BORDER,
        },
    );
    let wheel = Rect::from_center_size(
        Pos2::new(body.center().x, body.min.y + h * 0.16),
        Vec2::new(w * 0.16, h * 0.2),
    );
    p.rect_filled(wheel, egui::Rounding::same(w * 0.08), PANEL_RAISED);
    // 传感器点
    let sensor = Pos2::new(body.center().x, body.min.y + h * 0.52);
    p.circle_filled(sensor, 5.0, alpha(accent, 60));
    p.circle_filled(sensor, 2.4, accent);
    // 虚拟偏移矢量
    if offset.length() > 0.5 {
        let tip = Pos2::new(sensor.x + offset.x, sensor.y + offset.y);
        p.line_segment(
            [sensor, tip],
            Stroke {
                width: 1.6,
                color: accent,
            },
        );
        p.circle_filled(tip, 3.2, accent);
    }
}

pub fn centered_text(ui: &mut Ui, rect: Rect, text: &str, font: FontId, color: Color32) {
    let galley = ui.painter().layout(text.to_owned(), font, color, rect.width());
    ui.painter().galley(
        Pos2::new(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
}

pub fn hint_box(ui: &mut Ui, width: f32, text: &str, tone: Tone) {
    let (bg, fg) = tone_colors(tone);
    let font = f_tiny();
    let galley = ui.painter().layout(text.to_owned(), font, fg, width - 24.0);
    let h = galley.size().y + 20.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    ui.painter().rect_filled(rect, round(R_XS + 2.0), bg);
    ui.painter()
        .galley(Pos2::new(rect.min.x + 12.0, rect.min.y + 10.0), galley, fg);
}

pub fn placeholder(marker: &str) -> Align2 {
    let _ = marker;
    Align2::LEFT_TOP
}

// ---------------------------------------------------------------- 色带滑杆（官方 A HUB 风格）
/// 四段色带的采样色：浅蓝 → 草绿 → 暖黄 → 米白 → 灰
fn grad_at(t: f32) -> Color32 {
    const STOPS: [(f32, [u8; 3]); 5] = [
        (0.00, [0x7c, 0xc8, 0xff]),
        (0.30, [0x9f, 0xe0, 0x6b]),
        (0.55, [0xff, 0xe2, 0x8a]),
        (0.80, [0xff, 0xf4, 0xd6]),
        (1.00, [0xf1, 0xf2, 0xf5]),
    ];
    let t = t.clamp(0.0, 1.0);
    for w in STOPS.windows(2) {
        let (t0, c0) = w[0];
        let (t1, c1) = w[1];
        if t <= t1 {
            let k = if (t1 - t0).abs() < 1e-6 {
                0.0
            } else {
                (t - t0) / (t1 - t0)
            };
            let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * k).round() as u8;
            return Color32::from_rgb(m(c0[0], c1[0]), m(c0[1], c1[1]), m(c0[2], c1[2]));
        }
    }
    Color32::from_rgb(0xf1, 0xf2, 0xf5)
}

fn band_t(value: f32, min: f32, max: f32, log: bool) -> f32 {
    if log {
        let lo = min.max(1.0).ln();
        let hi = max.max(min + 1.0).ln();
        ((value.max(1.0).ln() - lo) / (hi - lo)).clamp(0.0, 1.0)
    } else {
        ((value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0)
    }
}

fn band_value(t: f32, min: f32, max: f32, step: f32, log: bool) -> f32 {
    let raw = if log {
        let lo = min.max(1.0).ln();
        let hi = max.max(min + 1.0).ln();
        (lo + t * (hi - lo)).exp()
    } else {
        min + t * (max - min)
    };
    let snapped = if step > 0.0 {
        (raw / step).round() * step
    } else {
        raw
    };
    snapped.clamp(min, max)
}

/// 官方 A HUB 的 DPI 条：色带 + 把手 + 数值气泡 + 刻度尺。
pub fn band_slider(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    value: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    ticks: &[f32],
    width: f32,
    log: bool,
) -> SliderOut {
    let h = 84.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let bar = Rect::from_min_size(
        Pos2::new(rect.min.x, rect.min.y + 30.0),
        Vec2::new(width, 14.0),
    );
    let resp = ui.interact(
        Rect::from_min_size(
            Pos2::new(rect.min.x, rect.min.y + 24.0),
            Vec2::new(width, bar.height() + 12.0),
        ),
        Id::new(id),
        Sense::click_and_drag(),
    );
    if resp.hovered() || resp.dragged() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    let mut changed = false;
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - bar.min.x) / bar.width().max(1.0)).clamp(0.0, 1.0);
            let v = band_value(t, min, max, step, log);
            if (v - *value).abs() > 1e-4 {
                *value = v;
                changed = true;
            }
        }
    }

    let t = band_t(*value, min, max, log);
    let p = ui.painter();
    let r = bar.height() * 0.5;
    // 圆头色带：逐列裁到圆形轮廓里，避免方角
    let step_px = 2.0;
    let cols = (bar.width() / step_px).ceil() as i32;
    for i in 0..cols {
        let x0 = bar.min.x + i as f32 * step_px;
        let x1 = (x0 + step_px).min(bar.max.x);
        let tt = ((x0 + x1) * 0.5 - bar.min.x) / bar.width().max(1.0);
        let mut half = r;
        let dx = (r - ((x0 + x1) * 0.5 - bar.min.x)).max(0.0);
        if x0 < bar.min.x + r {
            half = (r * r - dx * dx).max(0.0).sqrt() * 0.92 + 0.6;
        }
        let dxx = ((x0 + x1) * 0.5) - (bar.max.x - r);
        if dxx > 0.0 {
            half = (r * r - dxx * dxx).max(0.0).sqrt() * 0.92 + 0.6;
        }
        let c = grad_at(tt);
        p.rect_filled(
            Rect::from_min_max(
                Pos2::new(x0, bar.center().y - half),
                Pos2::new(x1, bar.center().y + half),
            ),
            0.0,
            c,
        );
    }

    let hx = bar.min.x + t * bar.width();
    // 竖直参考线（气泡 → 色带）
    p.line_segment(
        [
            Pos2::new(hx, bar.min.y - 16.0),
            Pos2::new(hx, bar.max.y + 2.0),
        ],
        Stroke {
            width: 1.0,
            color: alpha(ACCENT, 60),
        },
    );
    // 数值气泡
    let bubble_text = format!("{:.0}", *value);
    let bg = p.layout(bubble_text.clone(), f_small(), ACCENT_STRONG, f32::INFINITY);
    let bw = bg.size().x + 16.0;
    let bx = (hx - bw * 0.5).clamp(rect.min.x, rect.max.x - bw);
    let bubble = Rect::from_min_size(Pos2::new(bx, rect.min.y + 1.0), Vec2::new(bw, 22.0));
    p.rect_filled(bubble, round(6.0), Color32::from_rgb(0xe8, 0xf1, 0xff));
    p.galley(
        Pos2::new(bubble.center().x - bg.size().x * 0.5, bubble.center().y - bg.size().y * 0.5),
        bg,
        ACCENT_STRONG,
    );
    // 把手
    let center = Pos2::new(hx, bar.center().y);
    p.circle_filled(center, 11.0, Color32::WHITE);
    p.circle_stroke(
        center,
        11.0,
        Stroke {
            width: 1.4,
            color: if resp.hovered() || resp.dragged() {
                ACCENT_STRONG
            } else {
                Color32::from_rgb(0x9a, 0xa0, 0xaa)
            },
        },
    );
    p.circle_stroke(center, 5.0, Stroke { width: 1.2, color: alpha(ACCENT, 120) });

    // 刻度尺
    let ty = bar.max.y + 6.0;
    let mut last_label_x = f32::NEG_INFINITY;
    for v in ticks {
        if *v < min - 0.5 || *v > max + 0.5 {
            continue;
        }
        let tx = bar.min.x + band_t(*v, min, max, log) * bar.width();
        let active = (*v - *value).abs() < (step.max(1.0) * 0.5);
        p.line_segment(
            [
                Pos2::new(tx, ty),
                Pos2::new(tx, ty + if active { 7.0 } else { 4.0 }),
            ],
            Stroke {
                width: 1.0,
                color: if active { ACCENT } else { BORDER },
            },
        );
        let label = format!("{:.0}", v);
        let lg = p.layout(
            label,
            FontId::proportional(10.0),
            if active { TEXT } else { FAINT },
            f32::INFINITY,
        );
        let lx = (tx - lg.size().x * 0.5).clamp(rect.min.x, rect.max.x - lg.size().x);
        if lx - last_label_x > 30.0 {
            p.galley(Pos2::new(lx, ty + 9.0), lg, FAINT);
            last_label_x = lx;
        }
    }

    SliderOut {
        response: resp,
        changed,
    }
}
