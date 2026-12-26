use crate::app::{App, APP_NAME, APP_VERSION};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{Ui, Vec2};

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    heading(
        app,
        ui,
        w,
        "about",
        "关于",
        "用 Rust 重写的雷柏 VT3S 配置台：单文件、无驱动、无注入、无第三方运行时。",
        Some((&format!("v{}", APP_VERSION), Tone::Accent)),
    );
    ui.add_space(14.0);

    let h = 268.0;
    cols2(
        ui,
        app,
        w,
        GAP,
        h,
        0.5,
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "构建信息", "");
                ui.add_space(8.0);
                kv(ui, iw, "程序", APP_NAME);
                kv(ui, iw, "版本", &format!("v{}", APP_VERSION));
                kv(ui, iw, "语言 / 工具链", "Rust · stable-x86_64-pc-windows-msvc");
                kv(ui, iw, "界面", "egui / eframe 0.29（纯 CPU 渲染，glow 后端）");
                kv(ui, iw, "第三方运行时", "无（不需要 .NET / VCRedist / WebView2）");
                rule(ui, iw);
                kv(ui, iw, "字体", &app.font_path);
                kv(ui, iw, "帧率", &format!("{:.0} fps", app.fps));
            });
        },
        |_app, ui, cw| {
            card(ui, Vec2::new(cw, h), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "协议要点", "24AE:1411");
                ui.add_space(8.0);
                kv(ui, iw, "控制端点", "0xFF00 / 0x000E · 输出 33B · rid 0x06");
                kv(ui, iw, "特征端点", "0xFF00 / 0x000F · 特征 33B · rid 0x08");
                kv(ui, iw, "状态端点", "0xFF00 / 0x0002 · 输入 19B · rid 0x07");
                rule(ui, iw);
                kv(ui, iw, "读帧", "06 A5 A4 len addr bank");
                kv(ui, iw, "写帧", "06 A5 A5 len addr bank 00 00 data…");
                kv(ui, iw, "应答", "ACK 01 成功 / 02 忙 / 00 非法");
                kv(ui, iw, "配置组", "bank = 0x08 + 4 × group");
            });
        },
    );
    ui.add_space(GAP);

    let h2 = 230.0;
    card(ui, Vec2::new(w, h2), |ui| {
        let iw = inner(w);
        card_head(ui, iw, "安全边界", "只碰 HID 厂商寄存器");
        ui.add_space(8.0);
        para(
            ui,
            "不加载内核驱动、不签名、不注入任何进程、不挂钩输入、不读游戏内存、不做全局热键拦截。所有写入都是板载配置寄存器，写入后立刻回读校验，任一项不一致立即停止并报出具体 bank/addr。唯一改到系统的操作是「Windows 指针速度」与「关闭指针加速」两项，它们走 SystemParametersInfo，随改随撤。",
            f_small(),
            MUTED,
            iw,
        );
        ui.add_space(10.0);
        note(
            ui,
            iw,
            "仓库：https://github.com/nircikt/vt3s-hub　·　MIT License　·　问题反馈请附上「运行日志」浮层里的最后几行（点顶栏胶囊打开）。",
        );
    });
}
