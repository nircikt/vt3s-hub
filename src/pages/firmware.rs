use crate::app::{App, APP_VERSION};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{Ui, Vec2};

fn open_url(url: &str) {
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "firmware",
        "固件",
        "设备固件版本的只读通道，以及固件刷写能力的现状说明。",
        Some((
            if connected { "只读通道可用" } else { "未连接" },
            if connected { Tone::Ok } else { Tone::Bad },
        )),
    );
    ui.add_space(14.0);

    let fw = app
        .snap
        .as_ref()
        .map(|s| s.fw_version.clone())
        .unwrap_or_default();

    let h = 236.0;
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
                card_head(ui, iw, "鼠标固件", "全局寄存器 0x00:0x10");
                ui.add_space(6.0);
                let big = ui.painter().layout(
                    dash(&fw),
                    egui::FontId::proportional(30.0),
                    TEXT,
                    f32::INFINITY,
                );
                let (r, _) = ui.allocate_exact_size(big.size(), egui::Sense::hover());
                ui.painter().galley(r.min, big, TEXT);
                ui.add_space(4.0);
                para(
                    ui,
                    "读 0x00:0x10 起的 4 字节小端，单位 1/100（145 → V1.45）。这条路径与官方 A HUB 的 getFWVersion 同源，纯只读，不发解锁帧。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button(ui, "checkfw", "查看更新", Btn::Ghost, 108.0).clicked() {
                        open_url("https://github.com/nircikt/vt3s-hub/releases");
                    }
                    ui.add_space(8.0);
                    if button(ui, "refw", "重新读取", Btn::Soft, 108.0).clicked() {
                        app.link.send(crate::link::Job::Refresh);
                    }
                });
            });
        },
        |_app, ui, cw| {
            card(ui, Vec2::new(cw, h), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "接收器固件", "未暴露");
                ui.add_space(6.0);
                let big = ui.painter().layout(
                    "—".to_string(),
                    egui::FontId::proportional(30.0),
                    FAINT,
                    f32::INFINITY,
                );
                let (r, _) = ui.allocate_exact_size(big.size(), egui::Sense::hover());
                ui.painter().galley(r.min, big, FAINT);
                ui.add_space(4.0);
                para(
                    ui,
                    "接收器版本不在 bank 寄存器里，它走 0x7D2–0x7E0 的独立消息族，需要 65 字节特征报告 —— 而本机这台设备的 rid 0/1 都返回 87，只有 33 字节通道可用。所以这里留空，不猜数字。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(8.0);
                badge(ui, "读不到就不显示", Tone::Neutral);
            });
        },
    );
    ui.add_space(GAP);

    let h2 = 230.0;
    card(ui, Vec2::new(w, h2), |ui| {
        let iw = inner(w);
        card_head(ui, iw, "固件刷写", "本期不做");
        ui.add_space(6.0);
        para(
            ui,
            "官方刷写路径是「换 PID 重新枚举进 bootloader」：24AE:1411 变成 bootloader 的 PID 0x4611，再走 HID-DFU 或 WCH 串口 ISP。镜像 2MB（code_2M.bin），刷前会校验 0x1FFFFF 上限、codeSize 与 codeCrc。",
            f_small(),
            MUTED,
            iw,
        );
        ui.add_space(6.0);
        para(
            ui,
            "这条链路风险极高：进入 bootloader 后设备在设备管理器里是另一个身份，刷坏就变砖，而且没有官方镜像签名校验的下游保障。所以本程序不提供一键刷写，只做版本读取与更新提示。要刷固件请用官方 A HUB。",
            f_small(),
            MUTED,
            iw,
        );
        ui.add_space(10.0);
        note(
            ui,
            iw,
            &format!(
                "VT3S HUB {} · 只读固件通道 · 全部写入仅限配置组寄存器（0x88/0xC8/0x80/0x81/0xC0…0xDC）",
                APP_VERSION
            ),
        );
    });
}
