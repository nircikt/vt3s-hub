#![allow(dead_code)]
// 设计 token：部分尺度/字号暂未被页面引用
//! 设计 token —— 全部取自 dh-audio-center 站点 CSS :root 实测值。
//!
//! 站点 :root 有两层：第一层是戴灵 HUB 的橙色主题，紧跟的第二层（BOSE 层）把它整体
//! 覆盖成单色。页面上最终看到的一切黑/灰/白都来自第二层，所以本模块以第二层为准：
//!   --bg #f4f4f5 / --panel #ffffff / --panel-raised #f7f7f9 / --text #15171a
//!   --muted #7b828d / --faint #a3a8b2 / --accent #15171a / --accent-strong #000000
//!   --accent-soft #f2f2f4 / --border #e4e6ea / --border-soft #eceef1
//!   --radius 20px / --radius-sm 14px / --radius-xs 10px / 卡片无边框无阴影
use eframe::egui::{Color32, FontId, Rounding, Stroke};

// ---------- 颜色 ----------
pub const BG: Color32 = Color32::from_rgb(0xf4, 0xf4, 0xf5);
pub const PANEL: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
pub const PANEL_RAISED: Color32 = Color32::from_rgb(0xf7, 0xf7, 0xf9);
pub const TEXT: Color32 = Color32::from_rgb(0x15, 0x17, 0x1a);
pub const MUTED: Color32 = Color32::from_rgb(0x7b, 0x82, 0x8d);
pub const FAINT: Color32 = Color32::from_rgb(0xa3, 0xa8, 0xb2);
pub const ACCENT: Color32 = Color32::from_rgb(0x15, 0x17, 0x1a);
pub const ACCENT_STRONG: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0xf2, 0xf2, 0xf4);
pub const BORDER: Color32 = Color32::from_rgb(0xe4, 0xe6, 0xea);
pub const OK: Color32 = Color32::from_rgb(0x2f, 0xa8, 0x6a);
pub const WARN: Color32 = Color32::from_rgb(0xd9, 0x8a, 0x1f);
pub const BAD: Color32 = Color32::from_rgb(0xd9, 0x3d, 0x3d);

/// 强调色的浅底：单色主题下 --accent-soft 就是一个实色 #f2f2f4
pub const fn accent_soft(_alpha: u8) -> Color32 {
    ACCENT_SOFT
}

pub fn alpha(color: Color32, a: u8) -> Color32 {
    let [r, g, b, _] = color.to_array();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// 站点 --border-soft: rgba(0,0,0,.08) 叠在白底上的等效值
pub const BORDER_SOFT: Color32 = Color32::from_rgb(0xec, 0xee, 0xf1);
pub const TRACK: Color32 = Color32::from_rgb(0xf0, 0xf2, 0xf4);
pub const SWITCH_OFF: Color32 = Color32::from_rgb(0xe9, 0xeb, 0xef);

// ---------- 圆角 ----------
pub const R_CARD: f32 = 20.0;
pub const R_SM: f32 = 14.0;
pub const R_XS: f32 = 10.0;

pub const fn round(r: f32) -> Rounding {
    Rounding::same(r)
}

pub const STROKE_SOFT: Stroke = Stroke {
    width: 1.0,
    color: BORDER_SOFT,
};

// ---------- 字号 ----------
pub const FS_H1: f32 = 25.0;
pub const FS_H2: f32 = 15.0;
pub const FS_BODY: f32 = 14.0;
pub const FS_SMALL: f32 = 13.0;
pub const FS_TINY: f32 = 12.0;
pub const FS_EYEBROW: f32 = 10.0;
pub const FS_BIG: f32 = 34.0;

pub fn f_body() -> FontId {
    FontId::proportional(FS_BODY)
}
pub fn f_small() -> FontId {
    FontId::proportional(FS_SMALL)
}
pub fn f_tiny() -> FontId {
    FontId::proportional(FS_TINY)
}
pub fn f_h1() -> FontId {
    FontId::proportional(FS_H1)
}
pub fn f_h2() -> FontId {
    FontId::proportional(FS_H2)
}

// ---------- 布局常量 ----------
pub const SIDEBAR_W: f32 = 248.0;
pub const TOPBAR_H: f32 = 64.0;
pub const CONTENT_PAD: f32 = 26.0;
pub const GAP: f32 = 16.0;
pub const CARD_PAD: f32 = 22.0;

/// 站点正文行高 1.55
pub const LINE: f32 = 1.55;

/// 载入系统中文字体（微软雅黑优先），返回命中的字体路径。
pub fn install_fonts(ctx: &eframe::egui::Context) -> String {
    use eframe::egui;
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
        r"C:\Windows\Fonts\msyhl.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
    ];
    let mut hit = String::from("(default)");
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".to_owned(), egui::FontData::from_owned(bytes));
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "cjk".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("cjk".to_owned());
            hit = path.to_string();
            break;
        }
    }
    ctx.set_fonts(fonts);
    hit
}

/// 全局 style：干净、无额外留白，所有间距由页面自己给。
pub fn install_style(ctx: &eframe::egui::Context) {
    use eframe::egui;
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = PANEL_RAISED;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.selection.bg_fill = accent_soft(38);
    style.visuals.selection.stroke = Stroke {
        width: 1.0,
        color: ACCENT,
    };
    style.visuals.widgets.noninteractive.bg_stroke = STROKE_SOFT;
    style.visuals.widgets.inactive.bg_stroke = STROKE_SOFT;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.scroll.bar_width = 7.0;
    // 全局动效基准：0.05s 是「一眨眼」的量级 —— 看得见过渡，但永远等不到它。
    // 自绘控件用 crate::anim 的指数趋近；这条负责 egui 自带控件（滚动条、tooltip 等）。
    style.animation_time = 0.05;
    // 程序化滚动（scroll_to_rect）走高速 + 短时长，翻页不飘。
    style.scroll_animation =
        egui::style::ScrollAnimation::new(4000.0, egui::Rangef::new(0.04, 0.16));
    style.text_styles = [
        (egui::TextStyle::Small, FontId::proportional(FS_TINY)),
        (egui::TextStyle::Body, FontId::proportional(FS_BODY)),
        (egui::TextStyle::Button, FontId::proportional(FS_BODY)),
        (egui::TextStyle::Heading, FontId::proportional(FS_H2)),
        (egui::TextStyle::Monospace, FontId::monospace(FS_SMALL)),
    ]
    .into();
    ctx.set_style(style);
}
