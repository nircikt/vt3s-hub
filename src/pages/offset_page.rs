use crate::app::App;
use crate::offset::{self, Config};
use crate::pages::*;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{Ui, Vec2};

pub fn show(app: &mut App, ui: &mut Ui, w: f32) {
    let connected = app.snap.is_some();
    heading(
        app,
        ui,
        w,
        "virtual sensor offset",
        "虚拟偏移",
        "把「传感器不在旋转中心」这件事算进位移里：ω 滑动窗口估计 + φ 积分 + 刚体补偿。",
        Some((
            if connected { "评估模式" } else { "评估模式" },
            Tone::Accent,
        )),
    );
    ui.add_space(14.0);

    let h = 364.0;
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
                card_head(ui, iw, "补偿参数", "主机侧模型");
                ui.add_space(4.0);
                switch_row(
                    ui,
                    "voff_on",
                    "启用补偿",
                    "关掉就是原始轨迹，用来对比",
                    &mut app.offset_enabled,
                    iw,
                );
                ui.add_space(6.0);
                let mut r = app.offset_cfg.r_mm as f32;
                slider_row(
                    ui,
                    "voff_r",
                    "传感器→枢轴距离 r₀",
                    &mut r,
                    2.0,
                    40.0,
                    0.5,
                    iw,
                    |x| format!("{:.1} mm", x),
                );
                let mut dir = app.offset_cfg.r_dir_deg as f32;
                slider_row(
                    ui,
                    "voff_dir",
                    "r₀ 方向",
                    &mut dir,
                    0.0,
                    360.0,
                    5.0,
                    iw,
                    |x| format!("{:.0}°", x),
                );
                let mut win = app.offset_cfg.win as f32;
                slider_row(
                    ui,
                    "voff_win",
                    "ω 估计窗口",
                    &mut win,
                    2.0,
                    32.0,
                    1.0,
                    iw,
                    |x| format!("{:.0} 帧", x),
                );
                let mut gate = app.offset_cfg.gate_counts as f32;
                slider_row(
                    ui,
                    "voff_gate",
                    "位移门限",
                    &mut gate,
                    0.5,
                    4.0,
                    0.1,
                    iw,
                    |x| format!("{:.1} counts/帧", x),
                );
                let cfg = Config {
                    dpi: app.edit.slots[app.edit.active_index.min(app.edit.slots.len() - 1)].x as f64,
                    r_mm: r as f64,
                    r_dir_deg: dir as f64,
                    win: win as i32,
                    gate_counts: gate as f64,
                    phi_leak: app.offset_cfg.phi_leak,
                    phi_max_deg: app.offset_cfg.phi_max_deg,
                    enable: app.offset_enabled,
                };
                if (cfg.r_mm - app.offset_cfg.r_mm).abs() > 1e-6
                    || (cfg.r_dir_deg - app.offset_cfg.r_dir_deg).abs() > 1e-6
                    || cfg.win != app.offset_cfg.win
                    || (cfg.gate_counts - app.offset_cfg.gate_counts).abs() > 1e-6
                    || cfg.dpi != app.offset_cfg.dpi
                    || cfg.enable != app.offset_cfg.enable
                {
                    app.offset_cfg = cfg.clone();
                    app.offset_filter = offset::Filter::new(cfg);
                }
            });
        },
        |app, ui, cw| {
            card(ui, Vec2::new(cw, h), |ui| {
                let iw = inner(cw);
                card_head(ui, iw, "评估预览", "合成轨迹 · 不上板载");
                ui.add_space(4.0);
                let track = offset::synth_track(400, app.offset_cfg.dpi, app.offset_cfg.r_mm, 0.02, 6.0);
                let (raw, out, err) = offset::evaluate(&track, app.offset_cfg.clone());
                para(
                    ui,
                    "用一段带 0.02 rad/帧 角速度的合成轨迹，跑一遍补偿内核，看路径长度的偏差有多大 —— 这正是「甩枪时准星跑偏」的那部分误差。",
                    f_tiny(),
                    FAINT,
                    iw,
                );
                ui.add_space(12.0);
                let (area, _) = ui.allocate_exact_size(Vec2::new(iw, 132.0), egui::Sense::hover());
                let arrow = Vec2::new(
                    (app.offset_cfg.r_mm as f32 * 2.4).min(46.0),
                    0.0,
                );
                mouse_outline(ui.painter(), area, ACCENT, arrow);
                ui.add_space(8.0);
                kv(ui, iw, "原始路径长度", &format!("{:.0} counts", raw));
                kv(ui, iw, "补偿后路径长度", &format!("{:.0} counts", out));
                kv_row(
                    ui,
                    iw,
                    "相对偏差",
                    &format!("{:.2}%", err),
                    if err < 1.0 { OK } else { WARN },
                );
                ui.add_space(6.0);
                tinted(
                    ui,
                    &format!(
                        "当前 DPI {} · r₀ {:.1} mm · 窗口 {} 帧",
                        app.offset_cfg.dpi as u32, app.offset_cfg.r_mm, app.offset_cfg.win
                    ),
                    FAINT,
                );
            });
        },
    );
    ui.add_space(GAP);

    let h2 = 210.0;
    card(ui, Vec2::new(w, h2), |ui| {
        let iw = inner(w);
        card_head(ui, iw, "原理与边界", "v_pivot = v_sensor − ω × R(φ)·r₀");
        ui.add_space(6.0);
        para(
            ui,
            "传感器不在鼠标的旋转中心上，所以手掌一转，传感器就额外画出一段圆弧。刚体平面运动给出 v_sensor = v_pivot + ω × R(φ)·r₀：只要知道 ω 和 φ，就能把这段「多余」的位移减掉。r₀ 是设备坐标系里的固定矢量，设备转过 φ 后它跟着转，所以必须乘 R(φ)，否则方向会错。",
            f_small(),
            MUTED,
            iw,
        );
        ui.add_space(6.0);
        para(
            ui,
            "ω 用滑动窗口的角度差分估计：1000Hz 下单帧位移常常只有 1~7 counts，单帧差分会被 ±0.5 count 的量化噪声完全淹没（实测抑制率 0%），必须窗口化。φ 由 ω 积分并带 0.2%/帧 的慢速泄漏，防止长时间直线移动后积累漂移。",
            f_small(),
            MUTED,
            iw,
        );
        ui.add_space(8.0);
        note(
            ui,
            iw,
            "边界：本页是纯主机侧评估模型 —— 不写鼠标板载寄存器、不改 Windows 光标、不注入游戏进程。要真正改变鼠标输出，需要固件层支持，这条路没有走通。",
        );
    });
}
