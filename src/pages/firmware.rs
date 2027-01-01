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
    let rx_fw = app
        .snap
        .as_ref()
        .map(|s| s.receiver_fw_version.clone())
        .unwrap_or_default();
    let rx_usb = app
        .snap
        .as_ref()
        .map(|s| s.receiver_usb_version.clone())
        .unwrap_or_default();

    let h = 296.0;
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
                card_head(ui, iw, "鼠标固件", "只读 · 官方同源");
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
                    "从设备读 4 字节小端版本号，单位 1/100（145 → V1.45）。这条路径与官方 A HUB 的 getFWVersion 同源，纯只读，不发解锁帧。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(10.0);
                let fst = app.firmware_checker.state();
                match &fst.latest {
                    Some(info) => {
                        para(
                            ui,
                            &format!("官方最新驱动：V{}（{}更新）", info.version, info.date),
                            f_tiny(),
                            ACCENT,
                            iw,
                        );
                        ui.add_space(2.0);
                        para(
                            ui,
                            &format!("官方安装包：{}", info.file_name),
                            f_tiny(),
                            FAINT,
                            iw,
                        );
                        ui.add_space(5.0);
                        if button(ui, "fw_official_update", "下载更新", Btn::Primary, 118.0).clicked() {
                            open_url(&info.url);
                        }
                    }
                    None => {
                        para(ui, &fst.message, f_tiny(), FAINT, iw);
                        ui.add_space(2.0);
                        if button(ui, "check_fw_official", "检查官方固件更新", Btn::Soft, 136.0).clicked() {
                            app.firmware_checker.check_async(ui.ctx().clone());
                        }
                    }
                }
                ui.add_space(6.0);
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
                card_head(ui, iw, "接收器固件", "只读 · 官方同源");
                ui.add_space(6.0);
                let rx_big = if rx_fw.is_empty() { dash(&rx_usb) } else { rx_fw.clone() };
                let rx_col = if rx_big == "—" { FAINT } else { TEXT };
                let big = ui.painter().layout(
                    rx_big,
                    egui::FontId::proportional(30.0),
                    rx_col,
                    f32::INFINITY,
                );
                let (r, _) = ui.allocate_exact_size(big.size(), egui::Sense::hover());
                ui.painter().galley(r.min, big, rx_col);
                ui.add_space(4.0);
                para(
                    ui,
                    "按官方 A HUB 的 06 B0 00/01 只读命令解析 4 字节小端版本：00 为接收器 USB 固件，01 为透传/主控固件。与鼠标寄存器通道分离，不发解锁帧。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(8.0);
                let rx_detail = match (rx_usb.is_empty(), rx_fw.is_empty()) {
                    (false, false) => format!("接收器 USB：{rx_usb} · 透传/主控：{rx_fw}"),
                    (false, true) => format!("接收器 USB：{rx_usb} · 透传/主控：—"),
                    (true, false) => format!("接收器 USB：— · 透传/主控：{rx_fw}"),
                    (true, true) => "接收器版本：—".to_string(),
                };
                para(ui, &rx_detail, f_tiny(), ACCENT, iw);
                ui.add_space(8.0);
                badge(
                    ui,
                    if rx_usb.is_empty() && rx_fw.is_empty() { "读不到就不显示" } else { "官方命令已解析" },
                    if rx_usb.is_empty() && rx_fw.is_empty() { Tone::Neutral } else { Tone::Ok },
                );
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
            "官方刷写路径是「换 PID 重新枚举进 bootloader」：设备从 24AE:1411 切到 bootloader 专用 PID，再走 HID-DFU 或 WCH 串口 ISP。镜像 2MB（code_2M.bin），刷前会校验容量上限、codeSize 与 codeCrc。",
            f_small(),
            MUTED,
            iw,
        );
        ui.add_space(6.0);
        para(
            ui,
            "这条链路风险极高：进入 bootloader 后设备在设备管理器里是另一个身份，刷坏就变砖，而且没有官方镜像签名校验的下游保障。本程序不提供一键刷写，只做版本读取与官方更新提示；如需刷新固件请下载官方 A HUB 驱动并执行官方刷写流程。",
            f_small(),
            MUTED,
            iw,
        );
        ui.add_space(10.0);
        note(
            ui,
            iw,
            &format!(
                "VT3S HUB {} · 只读固件通道 · 全部写入仅限板载配置组",
                APP_VERSION
            ),
        );
    });
}
