#![allow(dead_code)]
// 组件库：部分控件为后续页面预留
//! 自绘控件库 —— 对齐 dh-audio-center 的卡片/胶囊/滑杆/开关视觉。
use crate::anim as anim;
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


/// 等宽网格行：先把 egui 的自动 item_spacing 清零，再按 gap 精确排布，
/// 保证 n 个格子加间距刚好等于可用宽度（不再被默认 8px 间距顶出卡片）。
pub fn grid_row(ui: &mut Ui, cols: usize, gap: f32, mut cell: impl FnMut(usize, &mut Ui, f32)) {
    let avail = ui.available_width();
    let n = cols.max(1) as f32;
    let cw = ((avail - gap * (n - 1.0)) / n).floor().max(20.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for i in 0..cols {
            cell(i, ui, cw);
            if i + 1 < cols {
                ui.add_space(gap);
            }
        }
    });
}


/// 自适应高度卡片：先占一个背景槽位（z 序在最底），再排版内容，
/// 最后按内容高度把背景补上 —— 卡片永远刚好包住内容，不留大块空白。
pub fn card_auto(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) -> Rect {
    let start = ui.cursor().min;
    let bg = ui.painter().add(egui::Shape::Noop);
    let inner_max = Rect::from_min_size(
        Pos2::new(start.x + CARD_PAD, start.y + CARD_PAD),
        Vec2::new((width - CARD_PAD * 2.0).max(40.0), f32::INFINITY),
    );
    let mut bottom = start.y + CARD_PAD;
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(inner_max)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            add(ui);
            bottom = ui.min_rect().max.y;
        },
    );
    let h = (bottom - start.y) + CARD_PAD;
    let rect = Rect::from_min_size(start, Vec2::new(width, h));
    ui.painter()
        .set(bg, egui::Shape::rect_filled(rect, round(R_CARD), PANEL));
    ui.advance_cursor_after_rect(rect);
    rect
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
            // 自检：内容超出卡片内边距时落盘（VT3S_OVERFLOW=1 时启用），用来定位「UI 被遮挡」
            if std::env::var("VT3S_OVERFLOW").is_ok() {
                let used = ui.min_rect();
                let dx = used.max.x - inner.max.x;
                let dy = used.max.y - inner.max.y;
                if dx > 0.5 || dy > 0.5 {
                    if let Ok(mut f) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(std::env::temp_dir().join("vt3s-overflow.txt"))
                    {
                        use std::io::Write;
                        let _ = writeln!(
                            f,
                            "card x={:.0} w={:.0} | inner.max.x={:.0} | used.max.x={:.0} dx={:.1} used.max.y={:.0} inner.max.y={:.0} dy={:.1}",
                            rect.min.x, rect.width(), inner.max.x, used.max.x, dx, used.max.y, inner.max.y, dy
                        );
                    }
                }
            }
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
    let rid = Id::new(id);
    let resp = ui.interact(rect, rid, Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *on = !*on;
    }
    // 两个按钮用 egui 原生 Button（在 painter() 之前分配，避免借用冲突与覆盖）
    // 两个按钮用 egui 原生 Button（在 painter() 之前分配，避免借用冲突与覆盖）

    // 旋钮位移与底色同步缓动：0.05s 收尾，点下去像被吸过去而不是瞬移。
    let t = anim::ease_on(ui, rid.with("t"), *on, 0.05);
    // 按住时轨道轻微压扁、旋钮放大，松手回弹 —— 触感反馈。
    let down = resp.is_pointer_button_down_on();
    let squash = anim::ease(ui, rid.with("sq"), if down { 1.6 } else { 0.0 }, 0.02);
    let track = Rect::from_center_size(
        rect.center(),
        Vec2::new(rect.width(), (rect.height() - squash).max(16.0)),
    );
    let p = ui.painter();
    p.rect_filled(track, round(999.0), anim::mix(SWITCH_OFF, ACCENT, t));
    let r = anim::ease(ui, rid.with("kr"), if down { 10.2 } else { 9.5 }, 0.02);
    let cx = anim::lerp(
        track.min.x + 3.0 + r,
        track.max.x - 3.0 - r,
        t,
    );
    p.circle_filled(Pos2::new(cx, track.center().y), r, Color32::WHITE);
    resp
}

// ---------------------------------------------------------------- 滑杆
pub struct SliderOut {
    pub response: Response,
    pub changed: bool,
}

/// 拖动起点：按下时的指针位置 + 按下时的值。
/// 每帧都用「起点值 + 总位移」重算，绝不能拿「当前值」再叠加位移——那会一帧一帧累加，
/// 把手跑得比鼠标快，看起来就是一跳一跳、拖不住。
#[derive(Clone, Copy, Default)]
struct SliderDrag {
    pos: Vec2,
    value: f32,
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
    // 轨道本身只有 8px，但整行 36px 都是可点击/拖拽区域，鼠标不用瞄准细线。
    let width = if width.is_finite() { width.max(1.0) } else { 1.0 };
    let h = 36.0;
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
    let steps = if step > 0.0 {
        ((max - min) / step).round().max(1.0)
    } else {
        0.0
    };
    let snap = |raw: f32| -> f32 {
        if step > 0.0 {
            let idx = ((raw - min) / step).round().clamp(0.0, steps);
            (min + idx * step).clamp(min, max)
        } else {
            raw.clamp(min, max)
        }
    };
    // 按下第一帧记下起点（位置 + 值），整段拖动都从起点算总位移，
    // 指针在把手上按下不会瞬移，也不会因为逐帧累加而越拖越快。
    if (resp.drag_started() || resp.dragged())
        && ui.memory(|m| m.data.get_temp::<SliderDrag>(rid)).is_none()
    {
        if let Some(pos) = resp.interact_pointer_pos() {
            ui.memory_mut(|m| {
                m.data.insert_temp(
                    rid,
                    SliderDrag {
                        pos: pos.to_vec2(),
                        value: *value,
                    },
                )
            });
        }
    }
    if resp.dragged() {
        if let (Some(st), Some(pos)) = (
            ui.memory(|m| m.data.get_temp::<SliderDrag>(rid)),
            resp.interact_pointer_pos(),
        ) {
            let clamped = if steps > 0.0 {
                let px_per_step = (width / steps).max(1.0);
                let idx = ((st.value - min) / step + (pos.x - st.pos.x) / px_per_step)
                    .round()
                    .clamp(0.0, steps);
                snap(min + idx * step)
            } else {
                let px_per_unit = width / (max - min).max(f32::EPSILON);
                snap(st.value + (pos.x - st.pos.x) / px_per_unit)
            };
            if (clamped - *value).abs() > f32::EPSILON {
                *value = clamped;
                changed = true;
            }
        }
    } else if resp.clicked() {
        // 单击轨道 = 跳到该位置（不是拖动，不参与相对位移）
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - rect.min.x) / width).clamp(0.0, 1.0);
            let clamped = snap(min + t * (max - min));
            if (clamped - *value).abs() > f32::EPSILON {
                *value = clamped;
                changed = true;
            }
        }
    }
    if resp.drag_stopped() {
        ui.memory_mut(|m| m.data.remove_temp::<SliderDrag>(rid));
    }
    // 悬停时键盘 ← → 逐格微调，Shift+←/→ 一次跳 5 格
    if resp.hovered() {
        let (left, right, shift) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.modifiers.shift,
            )
        });
        if left || right {
            let dir = if right { 1.0 } else { -1.0 };
            let amount = if shift { 5.0 } else { 1.0 };
            let next = snap(*value + dir * amount * step.max(0.0));
            if (next - *value).abs() > f32::EPSILON {
                *value = next;
                changed = true;
            }
        }
    }
    let p = ui.painter();
    let track = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.center().y),
        Vec2::new(width, 8.0),
    );
    p.rect_filled(track, round(3.0), TRACK);
    let t = (( *value - min) / (max - min)).clamp(0.0, 1.0);
    let hx = rect.min.x + t * width;
    // 值是按 step 跳的，位置却不能跟着跳：0.02s 的缓动把台阶抹成连续滚动。
    // 一帧就走掉 ~57%，肉眼仍是 1:1 跟手，但拖动只剩顺滑。
    let vx = anim::ease(ui, rid.with("hx"), hx, 0.02);
    let hot = resp.hovered() || resp.dragged();
    let hov = anim::ease_on(ui, rid.with("hov"), hot, 0.035);
    let down = resp.is_pointer_button_down_on();
    let rad = anim::ease(
        ui,
        rid.with("r"),
        if down {
            11.3
        } else if hot {
            13.2
        } else {
            12.0
        },
        0.025,
    );
    if vx > track.min.x + 0.5 {
        let fill = Rect::from_min_max(track.min, Pos2::new(vx.min(track.max.x), track.max.y));
        p.rect_filled(fill, round(3.0), ACCENT);
    }
    let center = Pos2::new(vx, rect.center().y);
    p.circle_filled(center, rad, Color32::WHITE);
    p.circle_stroke(
        center,
        rad,
        Stroke {
            width: 1.2,
            color: anim::mix(BORDER, ACCENT, hov),
        },
    );
    if hov > 0.01 {
        p.circle_filled(center, 5.0 * hov, ACCENT);
    }
    SliderOut {
        response: resp,
        changed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_safe_handles_reversed_and_nan_bounds() {
        // 线上崩溃现场：min = -14.399994，max = -115.399994（上界小于下界）
        assert_eq!(clamp_safe(-50.0, -14.399994, -115.399994), -14.399994);
        assert_eq!(clamp_safe(10.0, 0.0, 300.0), 10.0);
        assert_eq!(clamp_safe(-5.0, 0.0, 300.0), 0.0);
        assert_eq!(clamp_safe(500.0, 0.0, 300.0), 300.0);
        assert!(clamp_safe(f32::NAN, 0.0, 300.0).is_finite());
        assert!(clamp_safe(1.0, f32::NAN, f32::NAN).is_finite());
    }

    /// 极窄窗口（首帧/卡片内宽为负）时，band_slider 与 slider 不得 panic。
    #[test]
    fn band_slider_survives_negative_width() {
        let ctx = egui::Context::default();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(200.0, 600.0))),
            ..Default::default()
        };
        let mut v = 800.0f32;
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for w in [-101.0f32, -1.0, 0.0, 4.0, f32::NAN] {
                    let out = band_slider(
                        ui,
                        ("band", w.to_bits()),
                        &mut v,
                        100.0,
                        26000.0,
                        100.0,
                        &[400.0, 800.0, 1600.0, 3200.0],
                        w,
                        true,
                    );
                    assert!(!out.changed);
                }
                for w in [-101.0f32, 0.0, f32::NAN] {
                    let _ = slider(ui, ("s", w.to_bits()), &mut v, 0.0, 1.0, 0.01, w);
                    let _ = angle_dial(ui, Id::new(("a", w.to_bits())), &mut 0, -20, 20, w);
                }
            });
        });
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
    let n = items.len().max(1);
    let seg_w = (width - 6.0) / n as f32;
    let mut changed = false;
    // 先收点击，再画：这样点中的那一帧胶囊就开始朝新位置滑，不会晚一帧。
    for i in 0..n {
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
    }
    // 白色胶囊按「浮点索引」滑过去，途经的标签同步交叉淡入淡出。
    let idx = anim::ease(ui, Id::new((id, "idx")), *sel as f32, 0.055);
    let p = ui.painter();
    p.rect_filled(rect, round(999.0), ACCENT_SOFT);
    let cap = Rect::from_min_size(
        Pos2::new(rect.min.x + 3.0 + seg_w * idx, rect.min.y + 3.0),
        Vec2::new(seg_w, h - 6.0),
    );
    p.rect_filled(cap, round(999.0), Color32::WHITE);
    for (i, label) in items.iter().enumerate() {
        let seg = Rect::from_min_size(
            Pos2::new(rect.min.x + 3.0 + seg_w * i as f32, rect.min.y + 3.0),
            Vec2::new(seg_w, h - 6.0),
        );
        let w = (1.0 - (i as f32 - idx).abs()).clamp(0.0, 1.0);
        let color = anim::mix(MUTED, TEXT, w);
        let galley = p.layout(label.to_string(), f_small(), color, f32::INFINITY);
        p.galley(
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
    let rid = Id::new(id);
    let resp = ui.interact(rect, rid, Sense::click());
    let enabled = ui.is_enabled();
    if resp.hovered() && enabled {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    // hover 0.03s 淡入，按下 0.965 缩放：反馈立刻到，但不闪。
    let hov = anim::ease_wall(ui, rid.with("hov"), if resp.hovered() && enabled { 1.0 } else { 0.0 }, 0.03);
    let sc = anim::press_scale_wall(ui, rid.with("pr"), &resp, 0.965);
    let (bg, fg) = match kind {
        Btn::Primary => {
            if !enabled {
                (SWITCH_OFF, FAINT)
            } else {
                (anim::mix(ACCENT, ACCENT_STRONG, hov), Color32::WHITE)
            }
        }
        Btn::Ghost => (
            anim::mix(Color32::WHITE, PANEL_RAISED, hov * 0.9),
            anim::mix(TEXT, ACCENT_STRONG, hov),
        ),
        Btn::Soft => (
            anim::mix(Color32::WHITE, PANEL_RAISED, hov),
            anim::mix(MUTED, TEXT, hov),
        ),
    };
    let p = ui.painter();
    let r = Rect::from_center_size(
        rect.center(),
        Vec2::new(rect.width() * sc, rect.height() * sc),
    );
    p.rect_filled(r, round(999.0), bg);
    let galley = p.layout(
        label.to_string(),
        FontId::proportional(FS_SMALL * sc),
        fg,
        f32::INFINITY,
    );
    p.galley(
        Pos2::new(
            r.center().x - galley.size().x * 0.5,
            r.center().y - galley.size().y * 0.5,
        ),
        galley,
        fg,
    );
    resp
}

/// 图标按钮（顶栏圆钮）
pub fn icon_button(ui: &mut Ui, id: &str, kind: Icon, size: f32) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let rid = Id::new(id);
    let resp = ui.interact(rect, rid, Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    let hov = anim::ease_on(ui, rid.with("hov"), resp.hovered(), 0.03);
    let sc = anim::press_scale(ui, rid.with("pr"), &resp, 0.9);
    if hov > 0.01 {
        // 圆形底从中心长出来，而不是整块闪现
        ui.painter().circle_filled(
            rect.center(),
            size * 0.5 * hov,
            alpha(PANEL_RAISED, (255.0 * hov) as u8),
        );
    }
    let ir = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.46 * sc));
    icon(ui.painter(), ir, kind, anim::mix(MUTED, TEXT, hov));
    resp
}

/// 侧栏导航项：40 高、圆角 12、激活态浅灰底 + 左侧 3px 橙色指示条。
pub fn nav_item(ui: &mut Ui, id: &str, kind: Icon, label: &str, active: bool, width: f32) -> Response {
    nav_item_with_pill(ui, id, kind, label, active, width, None)
}

/// 同一个 `rect` 同时用于激活胶囊与文字/图标定位，避免侧栏预估行高与实际
/// 布局不一致时出现「灰块错一行」或「飘在两行中间」。
pub fn nav_item_with_pill(
    ui: &mut Ui,
    id: &str,
    kind: Icon,
    label: &str,
    active: bool,
    width: f32,
    pill: Option<egui::Color32>,
) -> Response {
    let h = 40.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let rid = Id::new(id);
    let resp = ui.interact(rect, rid, Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    let hov = anim::ease_wall(ui, rid.with("hov"), if resp.hovered() && !active { 1.0 } else { 0.0 }, 0.03);
    let act = anim::ease_wall(ui, rid.with("act"), if active { 1.0 } else { 0.0 }, 0.05);
    let p = ui.painter();
    if hov > 0.01 && !active {
        p.rect_filled(
            rect,
            round(R_SM - 2.0),
            alpha(PANEL_RAISED, (255.0 * hov) as u8),
        );
    }
    if active {
        if let Some(bg) = pill {
            p.rect_filled(rect, round(R_SM - 2.0), bg);
        }
    }
    let ink = anim::mix(MUTED, TEXT, act.max(hov * 0.7));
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

// ---------------------------------------------------------------- 传感器角度表盘
/// 官方 A HUB 风格圆形角度表盘：±30° 蓝色弧 + 蓝色指针 + 黄色位置点 + ±0.1° 步进按钮。
/// 角度以 0.1° 为单位（`angle` = 度数 ×10）；支持弧上拖动/点击设定、
/// 左右按钮 0.1° 微调，以及点大数字直接键入（回车确认、Esc 取消）。
pub fn angle_dial(
    ui: &mut Ui,
    id: Id,
    angle: &mut i32,
    min: i32,
    max: i32,
    width: f32,
) -> Response {
    #[derive(Clone, Copy, Default)]
    struct DialDrag {
        pos: Vec2,
        angle: i32,
    }

    const BLUE_ARC: Color32 = Color32::from_rgb(0xd5, 0xe2, 0xfa);
    const BLUE: Color32 = Color32::from_rgb(0x2f, 0x6b, 0xff);
    const BLUE_SOFT: Color32 = Color32::from_rgb(0xe6, 0xee, 0xff);
    const YELLOW: Color32 = Color32::from_rgb(0xff, 0xe6, 0x00);
    const DIAL_BG: Color32 = Color32::from_rgb(0xf4, 0xf5, 0xf7);
    const HUB: Color32 = Color32::from_rgb(0xe9, 0xee, 0xf7);

    let width = if width.is_finite() { width.max(120.0) } else { 120.0 };
    let scale = (width / 560.0).clamp(0.72, 1.15);
    let r_arc = 148.0 * scale; // 蓝色弧半径
    let ctrl_h = 72.0 * scale;
    // 圆盘只画上半圈：高度按「顶部留白 + 弧半径 + 中心圆盘」算，不再给下半圈留空
    let dial_h = 28.0 * scale + r_arc + 64.0 * scale + 22.0 * scale;
    let total_h = dial_h + ctrl_h;


    let outer_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(width, total_h));
    let (_outer, outer_resp) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());
    // 底部：左 ◀ / 角度数字 / 右 ▶
    let ctrl_y = outer_rect.min.y + dial_h + 8.0 * scale;
    let btn = 48.0 * scale;
    let btn_left = Rect::from_min_size(
        Pos2::new(outer_rect.min.x + 56.0 * scale, ctrl_y),
        Vec2::splat(btn),
    );
    let btn_right = Rect::from_min_size(
        Pos2::new(outer_rect.max.x - btn - 56.0 * scale, ctrl_y),
        Vec2::splat(btn),
    );
    let left_resp = ui.interact(btn_left, id.with("btn_left"), Sense::click());
    let right_resp = ui.interact(btn_right, id.with("btn_right"), Sense::click());
    // 中间的大数字：点一下进入直接输入（一位小数）
    let num_rect = Rect::from_min_max(
        Pos2::new(btn_left.max.x + 10.0 * scale, ctrl_y),
        Pos2::new(btn_right.min.x - 10.0 * scale, ctrl_y + btn),
    );
    let num_id = id.with("num");
    let typing_id = id.with("typing_on");
    let buf_id = id.with("typing_buf");
    let fresh_id = id.with("typing_fresh");
    let mut is_typing = ui.memory(|m| m.data.get_temp::<bool>(typing_id).unwrap_or(false));
    let mut typed = ui
        .memory(|m| m.data.get_temp::<String>(buf_id))
        .unwrap_or_default();
    // 刚点开数字时缓冲区里是当前值：第一次敲键/退格直接整段替换，像「全选后输入」那样
    let mut fresh = ui
        .memory(|m| m.data.get_temp::<bool>(fresh_id).unwrap_or(false));
    let num_resp = ui.interact(num_rect, num_id, Sense::click());
    let mut changed = false;
    // 表盘圆心与半径（不裁切整圆）
    let cx = outer_rect.center().x;
    let r_dots = 104.0 * scale; // 小圆点刻度半径
    let r_hub = 64.0 * scale; // 中心浅灰圆盘半径
    let needle_len = 86.0 * scale;
    let cy = outer_rect.min.y + 28.0 * scale + r_arc;
    let p = ui.painter();

    // 角度 → 屏幕坐标：-30° 在左侧、+30° 在右侧，0° 正上
    let point = |deg: f32, r: f32| -> Pos2 {
        let a = deg.to_radians() - std::f32::consts::FRAC_PI_2;
        Pos2::new(cx + r * a.cos(), cy + r * a.sin())
    };

    // 1. 浅灰内盘（扇形，从 -30° 到 +30°，半径 r_dots+14）
    let r_sector = r_dots + 20.0 * scale;
    let mut sector = vec![point(-30.0, 0.0)];
    for i in 0..=48 {
        sector.push(point(-30.0 + 60.0 * i as f32 / 48.0, r_sector));
    }
    sector.push(point(30.0, 0.0));
    p.add(egui::Shape::convex_polygon(sector, DIAL_BG, Stroke::NONE));

    // 2. 蓝色外弧（-30°…+30°，圆头线帽由分段折线近似）
    let arc_pts: Vec<Pos2> = (0..=96)
        .map(|i| point(-30.0 + 60.0 * i as f32 / 96.0, r_arc))
        .collect();
    p.add(egui::Shape::line(
        arc_pts,
        Stroke {
            width: 16.0 * scale,
            color: BLUE_ARC,
        },
    ));
    for deg in [-30.0f32, 30.0] {
        p.circle_filled(point(deg, r_arc), 8.0 * scale, BLUE_ARC);
    }

    // 3. 蓝色小圆点刻度（每 5°，沿浅灰圆弧外排布）
    for deg in (-30..=30).step_by(5) {
        p.circle_filled(point(deg as f32, r_dots), 2.6 * scale, BLUE);
    }

    // 4. 刻度文字 -30° / -15° / 0° / 15° / 30°，排在扇形外侧、互不挤压
    for (deg, label, dx, dy) in [
        (-30.0f32, "-30°", -6.0f32, 6.0f32),
        (-15.0, "-15°", -14.0, 0.0),
        (0.0, "0°", 0.0, 0.0),
        (15.0, "15°", 14.0, 0.0),
        (30.0, "30°", 6.0, 6.0),
    ] {
        let g = p.layout(label.to_owned(), FontId::proportional(12.5 * scale), TEXT, f32::INFINITY);
        let pos = point(deg, r_sector + 10.0 * scale)
            + Vec2::new(dx * scale, dy * scale);
        p.galley(
            Pos2::new(pos.x - g.size().x * 0.5, pos.y - g.size().y * 0.5),
            g,
            TEXT,
        );
    }

    // 5. 中心浅灰圆盘 + 蓝色指针 + 蓝色中心点
    p.circle_filled(Pos2::new(cx, cy), r_hub, HUB);
    let a = (*angle as f32 / 10.0).clamp(min as f32 / 10.0, max as f32 / 10.0);

    // 6. 弧面拖拽/点击交互层（相对按下位置逐度移动，不把指针映射到绝对角度，避免卡顿/跳变）
    let dial_rect = Rect::from_min_size(
        Pos2::new(outer_rect.min.x, outer_rect.min.y),
        Vec2::new(width, dial_h),
    );
    let dial_id = id.with("dial");
    let dial_resp = ui.interact(dial_rect, dial_id, Sense::click_and_drag());
    let was_typing = is_typing;
    // 输入态：本帧的字符/按键都进缓冲区，回车或点到外面即终止
    if is_typing {
        let events = ui.input(|i| i.events.clone());
        let mut commit = false;
        let mut cancel = false;
        for ev in events {
            match ev {
                egui::Event::Text(t) => {
                    if fresh {
                        typed.clear();
                        fresh = false;
                    }
                    for ch in t.chars() {
                        if ch.is_ascii_digit() {
                            if typed.chars().count() < 6 {
                                typed.push(ch);
                            }
                        } else if ch == '.' {
                            if !typed.contains('.') && typed.chars().count() < 6 {
                                typed.push('.');
                            }
                        } else if ch == '-' && typed.is_empty() {
                            typed.push('-');
                        }
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    ..
                } => match key {
                    egui::Key::Backspace => {
                        if fresh {
                            typed.clear();
                            fresh = false;
                        } else {
                            typed.pop();
                        }
                    }
                    egui::Key::Enter => commit = true,
                    egui::Key::Escape => cancel = true,
                    _ => {}
                },
                _ => {}
            }
        }
        if ui.input(|i| i.pointer.any_click()) {
            let inside = ui.input(|i| {
                i.pointer
                    .hover_pos()
                    .map(|p| num_rect.contains(p))
                    .unwrap_or(false)
            });
            if !inside {
                commit = true;
            }
        }
        if cancel {
            is_typing = false;
            typed.clear();
            fresh = false;
        } else if commit {
            if let Ok(v) = typed.trim().parse::<f32>() {
                let next = (v * 10.0).round().clamp(min as f32, max as f32) as i32;
                if next != *angle {
                    *angle = next;
                    changed = true;
                }
            }
            is_typing = false;
            typed.clear();
            fresh = false;
        }
    }
    if !is_typing && num_resp.clicked() {
        is_typing = true;
        fresh = true;
        typed = if *angle % 10 == 0 {
            format!("{}", *angle / 10)
        } else {
            format!("{:.1}", *angle as f32 / 10.0)
        };
    }

    if !was_typing {
        // 起点记「按下时的指针位置 + 角度」，每帧从起点重算，避免逐帧累加导致越拖越偏
        if (dial_resp.drag_started() || dial_resp.dragged())
            && ui.memory(|m| m.data.get_temp::<DialDrag>(dial_id)).is_none()
        {
            if let Some(pos) = dial_resp.interact_pointer_pos() {
                ui.memory_mut(|m| {
                    m.data.insert_temp(
                        dial_id,
                        DialDrag {
                            pos: pos.to_vec2(),
                            angle: *angle,
                        },
                    )
                });
            }
        }
        if dial_resp.dragged() {
            if let (Some(st), Some(pos)) = (
                ui.memory(|m| m.data.get_temp::<DialDrag>(dial_id)),
                dial_resp.interact_pointer_pos(),
            ) {
                let px_per_deg = (r_arc * std::f32::consts::FRAC_PI_6 / 60.0).max(1.0);
                let delta = (pos.x - st.pos.x) / px_per_deg;
                let next = (st.angle as f32 + delta * 10.0)
                    .round()
                    .clamp(min as f32, max as f32) as i32;
                if next != *angle {
                    *angle = next;
                    changed = true;
                }
            }
        } else if dial_resp.clicked() {
            if let Some(pos) = dial_resp.interact_pointer_pos() {
                let dx = pos.x - cx;
                let dy = -(pos.y - cy);
                let deg = dy.atan2(dx).to_degrees();
                let clamped = (deg * 10.0).round().clamp(min as f32, max as f32) as i32;
                if clamped != *angle {
                    *angle = clamped;
                    changed = true;
                }
            }
        }
        // ◀ ▶ 每次 0.1°：一次点击只走一格，长按也不会跳两格
        if left_resp.clicked() && *angle > min {
            *angle -= 1;
            changed = true;
        }
        if right_resp.clicked() && *angle < max {
            *angle += 1;
            changed = true;
        }
    }
    if dial_resp.drag_stopped() {
        ui.memory_mut(|m| m.data.remove_temp::<DialDrag>(dial_id));
    }
    if num_resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::Text);
    } else if dial_resp.hovered() || left_resp.hovered() || right_resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }

    // 7. 指针 + 顶部蓝色倒三角 + 黄色圆点 + 超大角度数字
    let needle_top = Pos2::new(cx, cy - needle_len);
    let p = ui.painter();
    p.line_segment(
        [Pos2::new(cx, cy), needle_top],
        Stroke {
            width: 7.0 * scale,
            color: BLUE,
        },
    );
    p.circle_filled(Pos2::new(cx, cy), 17.0 * scale, BLUE);
    // 指针位置缓动：逐度微调也是滑过去的，不闪跳。
    let a_vis = anim::ease(ui, id.with("needle"), a, 0.05);
    let marker = point(a_vis, r_arc);
    let tri_y = point(0.0, r_arc).y + 8.0 * scale;
    let tri = vec![
        Pos2::new(cx - 8.0 * scale, tri_y),
        Pos2::new(cx + 8.0 * scale, tri_y),
        Pos2::new(cx, tri_y + 13.0 * scale),
    ];
    p.add(egui::Shape::convex_polygon(tri, BLUE, Stroke::NONE));
    p.circle_filled(marker, 14.0 * scale, PANEL);
    p.circle_filled(marker, 11.0 * scale, YELLOW);
    p.circle_stroke(marker, 11.0 * scale, Stroke::new(2.0 * scale, BLUE));

    // 左右圆角方块按钮
    let lh = anim::ease_on(ui, left_resp.id.with("hov"), left_resp.hovered(), 0.03);
    let rh = anim::ease_on(ui, right_resp.id.with("hov"), right_resp.hovered(), 0.03);
    p.rect_filled(
        btn_left,
        round(10.0 * scale),
        anim::mix(BLUE_SOFT, BLUE_ARC, lh),
    );
    p.rect_filled(
        btn_right,
        round(10.0 * scale),
        anim::mix(BLUE_SOFT, BLUE_ARC, rh),
    );
    let tri_s = 11.0 * scale;
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(btn_left.center().x + tri_s * 0.55, btn_left.center().y - tri_s),
            Pos2::new(btn_left.center().x + tri_s * 0.55, btn_left.center().y + tri_s),
            Pos2::new(btn_left.center().x - tri_s * 0.7, btn_left.center().y),
        ],
        BLUE,
        Stroke::NONE,
    ));
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(btn_right.center().x - tri_s * 0.55, btn_right.center().y - tri_s),
            Pos2::new(btn_right.center().x - tri_s * 0.55, btn_right.center().y + tri_s),
            Pos2::new(btn_right.center().x + tri_s * 0.7, btn_right.center().y),
        ],
        BLUE,
        Stroke::NONE,
    ));

    if is_typing {
        // 输入态：白底圆角框 + 蓝描边 + 闪烁光标，键入 1.1 / -2.5 回车落地
        p.rect_filled(num_rect, round(10.0 * scale), Color32::WHITE);
        p.rect_stroke(
            num_rect,
            round(10.0 * scale),
            Stroke::new(1.6 * scale, BLUE),
        );
        let shown = if typed.is_empty() {
            "0".to_owned()
        } else {
            typed.clone()
        };
        let t = p.layout(
            shown,
            FontId::proportional(40.0 * scale),
            TEXT,
            f32::INFINITY,
        );
        let sz = t.size();
        let tpos = Pos2::new(
            num_rect.center().x - sz.x * 0.5,
            num_rect.center().y - sz.y * 0.5,
        );
        p.galley(tpos, t, TEXT);
        if (ui.input(|i| i.time) * 1.8) as i64 % 2 == 0 {
            let x = tpos.x + sz.x + 3.0 * scale;
            p.line_segment(
                [
                    Pos2::new(x, num_rect.center().y - sz.y * 0.30),
                    Pos2::new(x, num_rect.center().y + sz.y * 0.30),
                ],
                Stroke::new(2.0 * scale, BLUE),
            );
        }
        let hint = p.layout(
            "回车确认 · Esc 取消".to_owned(),
            FontId::proportional(10.5 * scale),
            FAINT,
            f32::INFINITY,
        );
        let hs = hint.size();
        p.galley(
            Pos2::new(
                num_rect.center().x - hs.x * 0.5,
                num_rect.min.y - hs.y - 6.0 * scale,
            ),
            hint,
            FAINT,
        );
    } else {
        if num_resp.hovered() {
            p.rect_filled(num_rect, round(10.0 * scale), BLUE_SOFT);
        }
        let big = format!("{:.1}°", *angle as f32 / 10.0);
        let bg = p.layout(
            big,
            FontId::proportional(48.0 * scale),
            TEXT,
            f32::INFINITY,
        );
        p.galley(
            Pos2::new(cx - bg.size().x * 0.5, ctrl_y + (btn - bg.size().y) * 0.5),
            bg,
            TEXT,
        );
    }
    ui.memory_mut(|m| {
        m.data.insert_temp(typing_id, is_typing);
        m.data.insert_temp(buf_id, typed.clone());
        m.data.insert_temp(fresh_id, fresh);
    });
    let mut resp = outer_resp;
    if changed {
        resp.mark_changed();
    }
    resp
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

/// AHUB 主页同款实心鼠标（俯视）：白色渐变机身 + 高亮按键 + 滚轮 + 侧键。
/// `selected` 对应改键页 8 个物理键：0 左键 / 1 右键 / 2 中键 / 3 滚轮上 /
/// 4 滚轮下 / 5 前进 / 6 后退 / 7 DPI 键。
pub fn mouse_art(p: &egui::Painter, rect: Rect, accent: Color32, selected: usize) {
    fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
        let t = t.clamp(0.0, 1.0);
        let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
    }
    /// 三列渐变条带：左/中/右各一色，横竖都能出体积感。
    fn band(p: &egui::Painter, rows: &[(Pos2, Pos2, Pos2, Color32, Color32, Color32)]) {
        if rows.len() < 2 {
            return;
        }
        let mut m = egui::Mesh::default();
        for (l, c, r, cl, cc, cr) in rows {
            m.colored_vertex(*l, *cl);
            m.colored_vertex(*c, *cc);
            m.colored_vertex(*r, *cr);
        }
        for i in 0..rows.len() - 1 {
            let a = (i * 3) as u32;
            let b = ((i + 1) * 3) as u32;
            m.add_triangle(a, a + 1, b + 1);
            m.add_triangle(a, b + 1, b);
            m.add_triangle(a + 1, a + 2, b + 2);
            m.add_triangle(a + 1, b + 2, b + 1);
        }
        p.add(egui::Shape::mesh(m));
    }
    /// 椭圆软阴影：几层递减 alpha 叠出模糊边。
    fn glow(p: &egui::Painter, c: Pos2, rx: f32, ry: f32, color: Color32, a0: u8) {
        for k in 0..4 {
            let f = 1.0 + k as f32 * 0.16;
            let a = (a0 as f32 * (1.0 - k as f32 * 0.24)).max(0.0) as u8;
            p.add(egui::Shape::convex_polygon(
                ellipse(c, rx * f, ry * f),
                alpha(color, a),
                Stroke::NONE,
            ));
        }
    }
    fn ellipse(c: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
        (0..54)
            .map(|i| {
                let a = i as f32 / 54.0 * std::f32::consts::TAU;
                Pos2::new(c.x + rx * a.cos(), c.y + ry * a.sin())
            })
            .collect()
    }

    let hw = (rect.width() * 0.30).min(rect.height() * 0.225);
    let w = hw * 2.0;
    let h = (hw * 2.95).min(rect.height() * 0.97);
    let cx = rect.center().x + rect.width() * 0.05;
    let top = rect.center().y - h * 0.49;
    let r_top = hw * 0.80;
    let r_bot = hw * 0.86;
    // 右手人体工学轮廓：顶部收窄、中段最宽、尾部略收并向左鼓出
    let hwf = |t: f32| -> f32 {
        let prof = {
            let top = 1.0 - 0.14 * (1.0 - (t / 0.40).min(1.0)).powf(1.7);
            let bot = 1.0 - 0.06 * ((t - 0.66).max(0.0) / 0.34).powf(1.8);
            (top * bot).clamp(0.80, 1.0)
        };
        let dy = t * h;
        let (d, r) = if dy < r_top {
            (r_top - dy, r_top)
        } else if dy > h - r_bot {
            (dy - (h - r_bot), r_bot)
        } else {
            (0.0, 1.0)
        };
        let inset = if d <= 0.0 {
            0.0
        } else {
            r - (r * r - d * d).max(0.0).sqrt()
        };
        (hw * prof - inset).max(0.0)
    };
    // 尾部向左的鼓包（掌心托）
    let skewf = |t: f32| -> f32 {
        let k = ((t - 0.45) / 0.55).clamp(0.0, 1.0);
        -hw * 0.05 * k * k
    };
    let y_of = |t: f32| top + h * t;

    // 落地阴影
    glow(
        p,
        Pos2::new(cx - hw * 0.02, y_of(1.0) - hw * 0.02),
        w * 0.44,
        h * 0.035,
        Color32::from_rgb(0x1a, 0x1f, 0x28),
        26,
    );

    const N: usize = 72;
    const SPLIT: f32 = 0.40;
    let seam = 1.7_f32;
    let blue_hi = Color32::from_rgb(0x53, 0x8c, 0xff);
    let blue_mid = Color32::from_rgb(0x2f, 0x6b, 0xff);
    let blue_lo = Color32::from_rgb(0x1b, 0x4b, 0xdc);
    let white_hi = Color32::from_rgb(0xff, 0xff, 0xff);
    let white_mid = Color32::from_rgb(0xf7, 0xf8, 0xfb);
    let white_lo = Color32::from_rgb(0xe3, 0xe7, 0xef);
    let edge = Color32::from_rgb(0xd2, 0xd8, 0xe2);
    let ink_dark = Color32::from_rgb(0x24, 0x28, 0x30);
    let ink_side = Color32::from_rgb(0x33, 0x38, 0x41);

    // 机身（后盖）
    let body: Vec<(Pos2, Pos2, Pos2, Color32, Color32, Color32)> = (0..=N)
        .map(|i| {
            let t = i as f32 / N as f32;
            let y = y_of(t);
            let hwt = hwf(t);
            let sx = skewf(t);
            let rim = (t * 2.2).min(1.0);
            let c_mid = if t < 0.03 {
                Color32::from_rgb(0xef, 0xf2, 0xf7)
            } else {
                mix(white_hi, white_lo, t.powf(1.25))
            };
            (
                Pos2::new(cx - hwt + sx, y),
                Pos2::new(cx + sx, y),
                Pos2::new(cx + hwt + sx, y),
                mix(edge, c_mid, 0.55 * rim),
                c_mid,
                mix(edge, c_mid, 0.42),
            )
        })
        .collect();
    band(p, &body);

    // 轮廓
    let mut outline: Vec<Pos2> = (0..=N)
        .map(|i| {
            let t = i as f32 / N as f32;
            Pos2::new(cx - hwf(t) + skewf(t), y_of(t))
        })
        .collect();
    outline.extend((0..=N).rev().map(|i| {
        let t = i as f32 / N as f32;
        Pos2::new(cx + hwf(t) + skewf(t), y_of(t))
    }));
    p.add(egui::Shape::line(
        outline,
        Stroke {
            width: 1.0,
            color: Color32::from_rgb(0xcf, 0xd5, 0xdf),
        },
    ));
    // 顶部高光
    p.add(egui::Shape::line(
        (0..=14)
            .map(|i| {
                let t = i as f32 / 14.0 * 0.22;
                Pos2::new(cx - hwf(t) * 0.72 + skewf(t), y_of(t) + 1.2)
            })
            .collect(),
        Stroke {
            width: 1.2,
            color: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 190),
        },
    ));

    // 左右键（0 ~ SPLIT）：选中的那只上蓝色 + 外发光
    for side in 0..2 {
        let left = side == 0;
        let on = (left && selected == 0) || (!left && selected == 1);
        let (hi, mid, lo) = if on {
            (blue_hi, blue_mid, blue_lo)
        } else {
            (white_hi, white_mid, white_lo)
        };
        if on {
            let c = Pos2::new(
                if left { cx - hw * 0.34 } else { cx + hw * 0.34 },
                y_of(SPLIT * 0.55),
            );
            glow(p, c, hw * 0.62, h * 0.17, blue_mid, 40);
        }
        let rows: Vec<(Pos2, Pos2, Pos2, Color32, Color32, Color32)> = (0..=N / 2)
            .map(|i| {
                let t = SPLIT * i as f32 / (N / 2) as f32;
                let y = y_of(t);
                let hwt = hwf(t);
                let base = mix(mix(hi, mid, (t / SPLIT).powf(0.85)), lo, (t / SPLIT).powf(2.4) * 0.55);
                let x_out = if left { cx - hwt } else { cx + hwt };
                let x_in = if left { cx - seam } else { cx + seam };
                let shade = if on {
                    mix(base, Color32::from_rgb(0x0d, 0x2f, 0x9a), 0.10)
                } else {
                    base
                };
                (
                    Pos2::new(x_out.min(x_in), y),
                    Pos2::new((x_out + x_in) * 0.5, y),
                    Pos2::new(x_out.max(x_in), y),
                    mix(shade, edge, 0.30),
                    mix(shade, Color32::WHITE, 0.16),
                    mix(shade, edge, 0.22),
                )
            })
            .collect();
        band(p, &rows);
        // 键面顶端的一道柔光
        p.add(egui::Shape::line(
            (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0 * 0.055;
                    let hwt = hwf(t);
                    Pos2::new(
                        if left {
                            cx - hwt + hw * 0.06
                        } else {
                            cx + hwt - hw * 0.06
                        },
                        y_of(t) + 1.0,
                    )
                })
                .collect(),
            Stroke {
                width: 1.3,
                color: if on {
                    Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 120)
                } else {
                    Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 210)
                },
            },
        ));
    }
    // 分模线
    p.line_segment(
        [
            Pos2::new(cx - hwf(SPLIT), y_of(SPLIT)),
            Pos2::new(cx + hwf(SPLIT), y_of(SPLIT)),
        ],
        Stroke {
            width: 1.0,
            color: Color32::from_rgba_unmultiplied(0x86, 0x8e, 0x9c, 115),
        },
    );
    p.line_segment(
        [Pos2::new(cx, y_of(0.02)), Pos2::new(cx, y_of(SPLIT))],
        Stroke {
            width: 1.0,
            color: Color32::from_rgba_unmultiplied(0x86, 0x8e, 0x9c, 95),
        },
    );

    // 滚轮：黑色软胶 + 横向纹路 + 顶部油光
    let wheel = Rect::from_min_max(
        Pos2::new(cx - w * 0.052, y_of(0.098)),
        Pos2::new(cx + w * 0.052, y_of(0.252)),
    );
    let wheel_on = matches!(selected, 2 | 3 | 4);
    if wheel_on {
        glow(
            p,
            wheel.center(),
            wheel.width() * 1.5,
            wheel.height() * 0.85,
            accent,
            34,
        );
    }
    p.rect(
        wheel,
        egui::Rounding::same(w * 0.052),
        if wheel_on {
            mix(ink_dark, accent, 0.55)
        } else {
            ink_dark
        },
        Stroke {
            width: 1.0,
            color: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 40),
        },
    );
    for k in 0..5 {
        let y = wheel.min.y + wheel.height() * (k as f32 + 0.9) / 5.6;
        p.line_segment(
            [
                Pos2::new(wheel.min.x + wheel.width() * 0.16, y),
                Pos2::new(wheel.max.x - wheel.width() * 0.16, y),
            ],
            Stroke {
                width: 1.0,
                color: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 30),
            },
        );
    }
    p.line_segment(
        [
            Pos2::new(wheel.min.x + wheel.width() * 0.30, wheel.min.y + wheel.height() * 0.16),
            Pos2::new(wheel.min.x + wheel.width() * 0.30, wheel.max.y - wheel.height() * 0.20),
        ],
        Stroke {
            width: 1.4,
            color: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 70),
        },
    );
    if matches!(selected, 3 | 4) {
        let dir = if selected == 3 { -1.0 } else { 1.0 };
        let yy = wheel.center().y - dir * wheel.height() * 0.18;
        p.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(cx, yy - dir * 3.4),
                Pos2::new(cx - 3.8, yy + dir * 2.6),
                Pos2::new(cx + 3.8, yy + dir * 2.6),
            ],
            Color32::WHITE,
            Stroke::NONE,
        ));
    }

    // DPI 键（滚轮后方的小药丸）
    let dpi = Rect::from_center_size(
        Pos2::new(cx, y_of(0.298)),
        Vec2::new(w * 0.104, h * 0.026),
    );
    p.rect(
        dpi,
        egui::Rounding::same(dpi.height() * 0.5),
        if selected == 7 {
            mix(ink_side, accent, 0.65)
        } else {
            mix(ink_side, Color32::WHITE, 0.12)
        },
        Stroke {
            width: 1.0,
            color: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 55),
        },
    );

    // 侧键（左侧鼓出，深色）
    for (idx, t, hh) in [(5usize, 0.470_f32, 0.052_f32), (6, 0.596, 0.046)] {
        let x0 = cx - hwf(t) + skewf(t) - w * 0.022;
        let b = Rect::from_min_size(
            Pos2::new(x0, y_of(t) - h * hh * 0.5),
            Vec2::new(w * 0.115, h * hh),
        );
        let on = selected == idx;
        if on {
            glow(p, b.center(), b.width() * 0.9, b.height() * 0.9, accent, 40);
        }
        p.rect(
            b,
            egui::Rounding::same(w * 0.030),
            if on { mix(ink_side, accent, 0.6) } else { ink_side },
            Stroke {
                width: 1.0,
                color: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 42),
            },
        );
        p.line_segment(
            [
                Pos2::new(b.min.x + b.width() * 0.22, b.min.y + 2.0),
                Pos2::new(b.max.x - b.width() * 0.22, b.min.y + 2.0),
            ],
            Stroke {
                width: 1.0,
                color: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 70),
            },
        );
    }

    // 尾部传感器环 + 品牌点
    let ring = Pos2::new(cx + skewf(0.86), y_of(0.86));
    p.circle_stroke(
        ring,
        w * 0.055,
        Stroke {
            width: 1.0,
            color: Color32::from_rgba_unmultiplied(0x9a, 0xa2, 0xb0, 150),
        },
    );
    p.circle_filled(ring, w * 0.014, Color32::from_rgb(0x3a, 0x40, 0x4a));

    // A HUB 式选中标注：圆点 + 引线 + 标签
    let label = match selected {
        0 => ("左键", Pos2::new(cx - hw * 0.52, y_of(0.22))),
        1 => ("右键", Pos2::new(cx + hw * 0.52, y_of(0.22))),
        2 => ("中键", wheel.center()),
        3 => ("滚轮上", Pos2::new(cx, wheel.min.y + 3.0)),
        4 => ("滚轮下", Pos2::new(cx, wheel.max.y - 3.0)),
        5 => ("前进", Pos2::new(cx - hw * 0.92, y_of(0.470))),
        6 => ("后退", Pos2::new(cx - hw * 0.92, y_of(0.596))),
        _ => ("DPI 键", dpi.center()),
    };
    let anchor = label.1;
    let lx = rect.left() + 6.0;
    let ly = rect.top() + 16.0;
    let g = p.layout(label.0.to_owned(), f_tiny(), MUTED, f32::INFINITY);
    p.galley(Pos2::new(lx, ly - g.size().y * 0.5), g.clone(), MUTED);
    let dot_from = Pos2::new(lx + g.size().x + 7.0, ly);
    let bend = Pos2::new(dot_from.x + 14.0, ly);
    p.add(egui::Shape::line(
        vec![dot_from, bend, Pos2::new(anchor.x - 6.0, anchor.y)],
        Stroke {
            width: 1.0,
            color: Color32::from_rgba_unmultiplied(0x7b, 0x82, 0x8d, 150),
        },
    ));
    p.circle_filled(dot_from, 2.6, MUTED);
    p.circle_filled(anchor, 3.6, Color32::WHITE);
    p.circle_stroke(
        anchor,
        3.6,
        Stroke {
            width: 1.4,
            color: accent,
        },
    );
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

/// 安全 clamp：上界小于下界（布局在首帧/极窄窗口里算出负宽度时会出现）或
/// 输入非有限值时都不 panic，直接贴到下界。
pub fn clamp_safe(x: f32, lo: f32, hi: f32) -> f32 {
    if !x.is_finite() || !lo.is_finite() || !hi.is_finite() {
        return if lo.is_finite() { lo } else { 0.0 };
    }
    if hi < lo {
        return lo;
    }
    x.max(lo).min(hi)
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
    // 卡片内容宽可能因为窗口极窄/首帧而算成 0 或负数，这里兜住，
    // 否则 rect 上下界反向会让下面的 clamp panic（panic=abort → 0xc0000409）。
    let width = if width.is_finite() { width.max(24.0) } else { 24.0 };
    let h = 84.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let bar = Rect::from_min_size(
        Pos2::new(rect.min.x, rect.min.y + 30.0),
        Vec2::new(width, 14.0),
    );
    let rid = Id::new(id);
    let resp = ui.interact(
        Rect::from_min_size(
            Pos2::new(rect.min.x, rect.min.y + 24.0),
            Vec2::new(width, bar.height() + 12.0),
        ),
        rid,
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
    let hx = bar.min.x + t * bar.width();
    // 把手位置缓动：DPI 最小步进 50，按格跳会「一顿一顿」，0.022s 把它抹平。
    let vx = anim::ease(ui, rid.with("hx"), hx, 0.022);
    let hov = anim::ease_on(
        ui,
        rid.with("hv"),
        resp.hovered() || resp.dragged(),
        0.03,
    );
    let press = anim::ease_on(ui, rid.with("dn"), resp.is_pointer_button_down_on(), 0.015);
    let rad = 11.0 + 1.5 * hov - 0.6 * press;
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

    // 竖直参考线（气泡 → 色带）
    p.line_segment(
        [
            Pos2::new(vx, bar.min.y - 16.0),
            Pos2::new(vx, bar.max.y + 2.0),
        ],
        Stroke {
            width: 1.0,
            color: alpha(ACCENT, (40.0 + 50.0 * hov) as u8),
        },
    );
    // 数值气泡
    let bubble_text = format!("{:.0}", *value);
    let bg = p.layout(bubble_text.clone(), f_small(), ACCENT_STRONG, f32::INFINITY);
    let bw = bg.size().x + 16.0;
    let bx = clamp_safe(vx - bw * 0.5, rect.min.x, rect.max.x - bw);
    let bubble = Rect::from_min_size(Pos2::new(bx, rect.min.y + 1.0), Vec2::new(bw, 22.0));
    p.rect_filled(bubble, round(6.0), Color32::from_rgb(0xe8, 0xf1, 0xff));
    p.galley(
        Pos2::new(bubble.center().x - bg.size().x * 0.5, bubble.center().y - bg.size().y * 0.5),
        bg,
        ACCENT_STRONG,
    );
    // 把手
    let center = Pos2::new(vx, bar.center().y);
    p.circle_filled(center, rad, Color32::WHITE);
    p.circle_stroke(
        center,
        rad,
        Stroke {
            width: 1.4,
            color: anim::mix(
                Color32::from_rgb(0x9a, 0xa0, 0xaa),
                ACCENT_STRONG,
                hov,
            ),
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
        let lx = clamp_safe(tx - lg.size().x * 0.5, rect.min.x, rect.max.x - lg.size().x);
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
