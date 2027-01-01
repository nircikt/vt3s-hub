use crate::app::{App, APP_NAME, APP_VERSION};
use crate::pages::*;
use crate::theme::*;
use crate::update::Phase;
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
                kv(ui, iw, "控制端点", "输出 33 字节 · 报文 06");
                kv(ui, iw, "特征端点", "特征 33 字节 · 报文 08");
                kv(ui, iw, "状态端点", "输入 19 字节 · 报文 07");
                rule(ui, iw);
                kv(ui, iw, "读帧", "06 A5 A4 len addr bank");
                kv(ui, iw, "写帧", "06 A5 A5 len addr bank 00 00 data…");
                kv(ui, iw, "应答", "ACK 01 成功 / 02 忙 / 00 非法");
                kv(ui, iw, "配置组", "3 组 · 每组 4 个字节区");
            });
        },
    );
    ui.add_space(GAP);

    let h2 = 230.0;
    card(ui, Vec2::new(w, h2), |ui| {
        let iw = inner(w);
        card_head(ui, iw, "安全边界", "只碰鼠标自己的厂商通道");
        ui.add_space(8.0);
        para(
            ui,
            "不加载内核驱动、不签名、不注入任何进程、不挂钩输入、不读游戏内存、不做全局热键拦截。所有写入都是板载配置项，写入后立刻回读校验，任一项不一致立即停止并报出具体位置。唯一改到系统的操作是「Windows 指针速度」与「关闭指针加速」两项，它们走 SystemParametersInfo，随改随撤。",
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

    ui.add_space(GAP);
    let h3 = 216.0;
    card(ui, Vec2::new(w, h3), |ui| {
        let iw = inner(w);
        card_head(ui, iw, "自动更新", "GitHub Releases");
        ui.add_space(8.0);
        let st = app.updater.state();
        let status = match st.phase {
            Phase::Idle => "启动后自动检查 · 每 6 小时复查一次".to_string(),
            Phase::Checking => "正在检查更新…".to_string(),
            Phase::UpToDate => format!("当前已是最新版本 v{APP_VERSION} · 无需更新"),
            Phase::Available => format!(
                "发现新版本 v{} · 可一键下载并覆盖安装",
                st.release.as_ref().map(|r| r.version.as_str()).unwrap_or("?")
            ),
            Phase::Downloading => format!(
                "正在下载 v{} · {:.1} / {:.1} MB",
                st.release.as_ref().map(|r| r.version.as_str()).unwrap_or("?"),
                st.received as f64 / 1_048_576.0,
                st.total.max(st.received) as f64 / 1_048_576.0
            ),
            Phase::Ready => "安装包已下载完成".to_string(),
            Phase::Installing => "正在安装更新…".to_string(),
            Phase::Failed => st.message.clone(),
        };
        para(ui, &status, f_small(), MUTED, iw);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if button(ui, "about_check_update", "检查更新", Btn::Ghost, 108.0).clicked() {
                app.updater.check_async(ui.ctx().clone());
            }
            // 只有真的拿到了新版本（含安装包地址）才给下载入口；检查失败时不显示死按钮
            if st.phase == Phase::Available && st.release.is_some() {
                if button(ui, "about_update_now", "下载并安装", Btn::Primary, 118.0).clicked() {
                    app.updater.download_async(ui.ctx().clone(), true);
                }
            }
            if st.phase == Phase::Ready {
                if button(ui, "about_install_now", "立即安装", Btn::Primary, 108.0).clicked() {
                    match app.updater.install() {
                        Ok(()) => std::process::exit(0),
                        Err(e) => app.toast(format!("安装启动失败：{e}"), ui.input(|i| i.time)),
                    }
                }
            }
        });
        ui.add_space(8.0);
        rule(ui, iw);
        ui.add_space(6.0);
        let auto = crate::autostart::is_enabled();
        ui.horizontal(|ui| {
            let label = if auto { "开机自启：已开启" } else { "开机自启：已关闭" };
            ui.label(egui::RichText::new(label).size(FS_SMALL).color(TEXT));
            ui.add_space(10.0);
            if button(ui, "about_autostart", if auto { "关闭自启" } else { "开启自启" }, Btn::Soft, 100.0).clicked() {
                match crate::autostart::set_enabled(!auto) {
                    Ok(()) => app.toast(if auto { "已关闭开机自启" } else { "已开启开机自启" }, ui.input(|i| i.time)),
                    Err(e) => app.toast(format!("设置开机自启失败：{e}"), ui.input(|i| i.time)),
                }
            }
        });
        para(ui, "当前用户启动项（HKCU Run），无需管理员权限；关闭即移除。", f_tiny(), FAINT, iw);
    });
}
