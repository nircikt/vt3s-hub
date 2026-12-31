use crate::link::{DevLink, Job};
use crate::model::{DeviceStatus, Settings, Snap};
use crate::pages;
use crate::sys;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Align2, Color32, Id, Layout, Pos2, Rect, Sense, Vec2};
use std::sync::atomic::Ordering;

pub const APP_NAME: &str = "VT3S HUB";
pub const APP_VERSION: &str = "1.0.29";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Dpi,
    Remap,
    Perf,
    Params,
    Mouse,
    Firmware,
    About,
}

impl Page {
    pub const ALL: [Page; 8] = [
        Page::Overview,
        Page::Dpi,
        Page::Remap,
        Page::Perf,
        Page::Params,
        Page::Mouse,
        Page::Firmware,
        Page::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Page::Overview => "概览",
            Page::Dpi => "DPI 设置",
            Page::Remap => "改键",
            Page::Perf => "性能",
            Page::Params => "参数",
            Page::Mouse => "鼠标设置",
            Page::Firmware => "固件",
            Page::About => "关于",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Page::Overview => Icon::Grid,
            Page::Dpi => Icon::Target,
            Page::Remap => Icon::Keys,
            Page::Perf => Icon::Bolt,
            Page::Params => Icon::Sliders,
            Page::Mouse => Icon::Mouse,
            Page::Firmware => Icon::Chip,
            Page::About => Icon::Info,
        }
    }
}

pub struct App {
    pub page: Page,
    pub link: DevLink,
    pub edit: Settings,
    pub snap: Option<Snap>,
    pub live: DeviceStatus,
    pub dirty: bool,
    pub epoch_seen: u64,
    pub loaded_epoch: u64,
    pub toast: Option<(String, f64)>,
    pub font_path: String,
    pub fps: f32,
    pub dpi_sel: usize,
    pub dpi_independent: bool,
    /// 概览页三张数字卡：正在就地改值的那一张（点击数字进入，点空白/Esc 收起）
    pub ov_edit: Option<usize>,
    /// 自己存的预设方案（先去掉写死的 4 个，改成用户增删）
    pub presets: Vec<crate::presets::UserPreset>,
    /// 预设命名/改名中：(要改的下标 None=新建, 输入框内容, 首键整段替换)
    pub preset_name: Option<(Option<usize>, String, bool)>,
    /// 预设删除二次确认：(下标, 计时起点)
    pub preset_del: Option<(usize, f64)>,
    pub remap_key: usize,
    pub remap_mode: usize,
    pub remap_tab: usize,
    /// 组合键的修饰键位图（Ctrl/Shift/Alt/Win）
    pub combo_mods: u8,
    /// 宏编辑器里选中的宏
    pub macro_sel: usize,
    /// 宏里「＋ 延迟」用的默认毫秒
    pub macro_delay: u32,
    #[allow(dead_code)]
    pub param_tab: usize,
    pub debounce_tab: usize,
    pub system_speed: f32,
    pub accel_off: bool,
    #[allow(dead_code)]
    pub scale: f32,
    pub show_log: bool,
    /// 调试用：--shot <path.ppm> 截一张图后退出；--page N 直接打开第 N 页
    pub shot: Option<String>,
    pub shot_page: Page,
    pub shot_delay: f64,
    pub frames: u32,
    /// 进程启动时刻：用于区分「刚打开还在连接」和「真的没插设备」
    pub opened: std::time::Instant,
    /// A HUB 式即时生效：草稿变化后待写入的防抖计时（秒）
    pub apply_at: Option<f64>,
    /// 最近一次已下发的设置，避免同一份草稿重复写入
    pub last_applied: Option<crate::model::Settings>,
    /// 系统托盘图标与电量提示（Windows）
    #[cfg(windows)]
    pub tray: Option<crate::tray::AppTray>,
    #[cfg(windows)]
    pub tray_icon_state: (i32, bool),
    /// 窗口已收到托盘里（关闭按钮 / Alt+F4 只隐藏，不退出进程）
    pub hidden: bool,
    /// 托盘菜单点了「退出」，允许真正的关闭
    pub quit: bool,
    /// 自检：--tray-selftest <path>，收进托盘后跑 3 秒，把「隐藏后还画出多少帧」写进报告
    pub selftest: Option<String>,
    pub hide_frames: u32,
    /// 自检：--toast-probe <文字>，每帧把轻提示重新点亮，方便离屏截图核对位置
    pub toast_probe: Option<String>,
    /// GitHub Releases 自动更新
    pub updater: crate::update::Updater,
    /// 官方驱动 / 固件更新查询
    pub firmware_checker: crate::firmware_update::FirmwareChecker,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        let font_path = install_fonts(&cc.egui_ctx);
        install_style(&cc.egui_ctx);
        cc.egui_ctx.set_pixels_per_point(cc.egui_ctx.pixels_per_point());

        let link = DevLink::new(cc.egui_ctx.clone());
        link.send(Job::Connect);

        let args: Vec<String> = std::env::args().collect();
        let shot = args
            .iter()
            .position(|a| a == "--shot")
            .and_then(|i| args.get(i + 1))
            .cloned();
        let shot_delay = args
            .iter()
            .position(|a| a == "--wait")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(3.0);
        let page = args
            .iter()
            .position(|a| a == "--page")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<usize>().ok())
            .and_then(|n| Page::ALL.get(n).copied())
            .unwrap_or(Page::Overview);
        let rtab = args
            .iter()
            .position(|a| a == "--rtab")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        // 截图自检用：--rmode N 直接切到第 N 种改键模式
        let rmode = args
            .iter()
            .position(|a| a == "--rmode")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0)
            .min(2);
        // 截图自检用：--ovedit N 让概览第 N 张数字卡直接进入改值态
        let ov_edit = args
            .iter()
            .position(|a| a == "--ovedit")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n < 3);
        // 截图自检用：--preset-new 直接展开「保存为方案」输入行，--preset-del N 直接进删除确认态
        let preset_new = args.iter().any(|a| a == "--preset-new");
        let preset_del = args
            .iter()
            .position(|a| a == "--preset-del")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<usize>().ok())
            .map(|n| (n, f64::INFINITY));
        let selftest = args
            .iter()
            .position(|a| a == "--tray-selftest")
            .and_then(|i| args.get(i + 1))
            .cloned();
        let toast_probe = args
            .iter()
            .position(|a| a == "--toast-probe")
            .and_then(|i| args.get(i + 1))
            .cloned();

        let live_seed = link.live();
        if crate::macros::is_enabled() {
            crate::macros::start();
        }
        let app = App {
            page,
            link,
            edit: Settings::default(),
            snap: None,
            live: live_seed,
            dirty: false,
            epoch_seen: 0,
            loaded_epoch: 0,
            toast: None,
            font_path,
            fps: 0.0,
            dpi_sel: 0,
            dpi_independent: false,
            ov_edit,
            presets: crate::presets::load(),
            preset_name: if preset_new {
                Some((None, String::new(), true))
            } else {
                None
            },
            preset_del,
            remap_key: 0,
            remap_mode: rmode,
            remap_tab: rtab.min(2),
            combo_mods: 0,
            macro_sel: 0,
            macro_delay: 120,
            param_tab: 0,
            debounce_tab: 0,
            system_speed: sys::get_mouse_speed() as f32,
            accel_off: !sys::pointer_accel_enabled(),
            scale: 1.0,
            show_log: false,
            shot,
            shot_page: page,
            shot_delay,
            frames: 0,
            opened: std::time::Instant::now(),
            apply_at: None,
            last_applied: None,
            #[cfg(windows)]
            tray: crate::tray::AppTray::new("VT3S HUB · 电量 —"),
            #[cfg(windows)]
            tray_icon_state: (-2, false),
            hidden: false,
            quit: false,
            selftest,
            hide_frames: 0,
            toast_probe,
            updater: crate::update::Updater::new(),
            firmware_checker: crate::firmware_update::FirmwareChecker::default(),
        };
        // 托盘动作走独立线程：窗口收进托盘后 egui 不出帧，点击恢复/退出不能挂在 UI 循环上
        #[cfg(windows)]
        if app.tray.is_some() {
            crate::tray::start_actions(cc.egui_ctx.clone());
        }
        app
    }

    pub fn toast(&mut self, text: impl Into<String>, now: f64) {
        self.toast = Some((text.into(), now));
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn apply(&mut self) {
        let settings = self.edit.clone();
        self.last_applied = Some(settings.clone());
        self.link.send(Job::Apply(settings));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 截图自检时锁死页面：窗口若被真实鼠标点到侧栏，也不影响这一张图的页码
        if self.shot.is_some() {
            self.page = self.shot_page;
        }
        // 关闭按钮 / Alt+F4 / 任务栏关闭：只收进托盘，进程继续跑；真正退出走托盘右键菜单
        if !self.quit && self.shot.is_none() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
        }
        let now = ctx.input(|i| i.time);
        self.fps = ctx.input(|i| i.stable_dt).recip().min(240.0);
        self.updater.maybe_auto_check(ctx);
        self.firmware_checker.maybe_auto_check(ctx);

        // 系统托盘：官方图标 + 实时电量；左键点击恢复窗口，右键原生菜单里退出。
        // 隐藏状态下 egui 不出帧，点击/退出由 tray.rs 的独立线程处理，这里只消费「恢复」请求。
        #[cfg(windows)]
        {
            if crate::tray::take_restore() {
                self.restore_window(ctx);
            }
        }

        // 首次连接成功 / 重新连接后把快照灌进编辑区
        let (epoch, connected, note, err) = {
            let st = self.link.state.lock().unwrap();
            (st.epoch, st.connected, st.last_action.clone(), st.error.clone())
        };
        if let Some(snap) = self.link.snapshot() {
            self.snap = Some(snap);
        }
        // epoch 在握手的瞬间就自增，但快照要等 refresh 读完才到位，所以这里等「快照真有」再灌编辑区
        if self.loaded_epoch != epoch {
            if let Some(snap) = self.snap.clone() {
                self.edit = Settings::from_snap(&snap);
                self.dpi_independent = self.edit.slots.iter().any(|s| s.x != s.y);
                self.dpi_sel = self.edit.active_index;
                self.loaded_epoch = epoch;
                self.epoch_seen = epoch;
                self.last_applied = None;
                self.apply_at = None;
            }
        }
        // 脏状态由「编辑区 vs 板载快照」实时算出，不依赖每个控件手动打标记
        self.dirty = self
            .snap
            .as_ref()
            .map(|s| crate::model::Settings::from_snap(s) != self.edit)
            .unwrap_or(false);
        self.live = self.link.live();
        let hw_busy = self.link.busy.load(Ordering::Relaxed);

        // 托盘电量文本与徽标：只在电量变化时写入
        #[cfg(windows)]
        {
            let bat = self.live.battery;
            let chg = self.live.charging;
            let text = battery_text(&self.live);
            let tip = format!("{} · 电量 {}", APP_NAME, text);
            if let Some(tray) = &self.tray {
                tray.update_text(&tip);
                if self.tray_icon_state != (bat, chg) {
                    self.tray_icon_state = (bat, chg);
                    if let Some(icon) = crate::tray::battery_badge_icon(bat, chg) {
                        let _ = tray.set_icon(icon);
                    }
                }
            }
        }
        // 与官方 A HUB 一致：设置一改就自动下发，不需要「应用到鼠标」按钮
        let pending = self.last_applied.as_ref() != Some(&self.edit);
        if self.dirty && pending && connected && !hw_busy {
            match self.apply_at {
                None => self.apply_at = Some(now + 0.08),
                Some(at) if now >= at => {
                    self.apply();
                    self.apply_at = None;
                }
                _ => {}
            }
        } else if !self.dirty || !pending {
            self.apply_at = None;
        }
        let busy = hw_busy || self.apply_at.is_some();

        // 标题栏：左侧鼠标图标 + 程序名，右侧最小化/最大化/关闭；整条空白都可拖窗口
        self.titlebar(ctx);

        // 侧栏
        egui::SidePanel::left("nav")
            .exact_width(SIDEBAR_W)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(16.0, 18.0)),
            )
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        Pos2::new(rect.max.x + 16.0, rect.min.y),
                        Pos2::new(rect.max.x + 16.0, rect.max.y),
                    ],
                    egui::Stroke {
                        width: 1.0,
                        color: BORDER_SOFT,
                    },
                );
                self.brand(ui);
                ui.add_space(18.0);
                let w = ui.available_width();
                let mut label = String::from("控制台");
                label.push('\u{2009}');
                let galley =
                    ui.painter()
                        .layout(label.to_uppercase(), f_tiny(), FAINT, f32::INFINITY);
                ui.painter()
                    .galley(Pos2::new(ui.cursor().min.x + 4.0, ui.cursor().min.y), galley, FAINT);
                ui.add_space(22.0);

                // 导航激活胶囊：跟着 Page::ALL 的序号滑过去，先画先入层，
                // 后面的图标/文字天然盖在它上面。
                {
                    let idx = Page::ALL
                        .iter()
                        .position(|p| *p == self.page)
                        .unwrap_or(0) as f32;
                    let slide = crate::anim::ease(ui, Id::new("nav-pill"), idx, 0.055);
                    let row_h = 40.0 + 2.0;
                    let pill = Rect::from_min_size(
                        Pos2::new(
                            ui.cursor().min.x,
                            ui.cursor().min.y + slide * row_h,
                        ),
                        Vec2::new(w, 40.0),
                    );
                    ui.painter()
                        .rect_filled(pill, round(R_SM - 2.0), ACCENT_SOFT);
                }

                for p in Page::ALL {
                    let active = self.page == p;
                    if nav_item(ui, p.label(), p.icon(), p.label(), active, w).clicked() {
                        self.page = p;
                    }
                    ui.add_space(2.0);
                }

                // 应用区：A HUB 式即时生效，不再放「应用到鼠标」按钮
                let footer_h = 56.0;
                let action_h = 34.0;
                let action_rect = Rect::from_min_size(
                    Pos2::new(ui.max_rect().min.x, ui.max_rect().max.y - footer_h - action_h - 6.0),
                    Vec2::new(w, action_h),
                );
                let hint = if !connected {
                    ("未连接设备", BAD)
                } else if busy {
                    ("正在写入板载…", FAINT)
                } else if self.dirty {
                    ("准备写入…", WARN)
                } else if err.is_some() {
                    ("上次写入失败", BAD)
                } else {
                    ("改动即时生效 · 与板载一致", FAINT)
                };
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(action_rect)
                        .layout(Layout::top_down(Align::Min)),
                    |ui| {
                        ui.horizontal(|ui| {
                            let g = ui.painter().layout(hint.0.to_string(), f_tiny(), hint.1, f32::INFINITY);
                            let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                            ui.painter().galley(r.min, g, hint.1);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, "refresh", Icon::Refresh, 24.0).clicked() {
                                    self.link.send(Job::Refresh);
                                }
                            });
                        });
                    },
                );

                // 底部状态
                let y = ui.max_rect().max.y - footer_h;
                let footer = Rect::from_min_size(
                    Pos2::new(ui.max_rect().min.x, y),
                    Vec2::new(w, footer_h),
                );
                ui.painter().rect_filled(footer, round(R_SM), PANEL_RAISED);
                if ui.interact(footer, Id::new("devfooter"), Sense::click()).clicked() {
                    self.show_log = !self.show_log;
                }
                let dot_color = if connected { OK } else { BAD };
                ui.painter()
                    .circle_filled(Pos2::new(footer.min.x + 14.0, footer.min.y + 20.0), 4.0, dot_color);
                let state_text = if connected {
                    let bat = if self.live.battery < 0 {
                        "电量读取中".to_string()
                    } else {
                        battery_text(&self.live)
                    };
                    format!(
                        "已连接 · {:04X} · {}",
                        self.link.state.lock().map(|s| s.pid).unwrap_or(0),
                        bat
                    )
                } else {
                    "未检测到设备".to_string()
                };
                let g1 = ui
                    .painter()
                    .layout(state_text, f_tiny(), TEXT, f32::INFINITY);
                ui.painter()
                    .galley(Pos2::new(footer.min.x + 26.0, footer.min.y + 12.0), g1, TEXT);
                let g2 = ui.painter().layout(
                    format!("VT3S HUB {} · Rust", APP_VERSION),
                    f_tiny(),
                    FAINT,
                    f32::INFINITY,
                );
                ui.painter()
                    .galley(Pos2::new(footer.min.x + 26.0, footer.min.y + 31.0), g2, FAINT);
            });

        // 内容
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(CONTENT_PAD);
                        // 首帧/窗口被系统压到极窄时 available_width 可能小于 padding，
                        // 这里兜住负值，避免把负宽度传进页面布局。
                        let inner_w = (ui.available_width() - CONTENT_PAD * 2.0).max(0.0);
                        if self.update_banner(ui, inner_w) {
                            ui.add_space(GAP);
                        }
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .max_rect(Rect::from_min_size(
                                    Pos2::new(
                                        ui.cursor().min.x + CONTENT_PAD,
                                        ui.cursor().min.y,
                                    ),
                                    Vec2::new(inner_w, ui.available_height()),
                                ))
                                .layout(Layout::top_down(Align::Min)),
                            |ui| {
                                // 内容区还没达到可排版宽度（首帧或窗口异常窄）就跳过页面，
                                // 等下一帧拿到真实尺寸再画。
                                if inner_w >= 320.0 {
                                    match self.page {
                                        Page::Overview => pages::overview::show(self, ui, inner_w),
                                        Page::Dpi => pages::dpi::show(self, ui, inner_w),
                                        Page::Remap => pages::remap::show(self, ui, inner_w),
                                        Page::Perf => pages::perf::show(self, ui, inner_w),
                                        Page::Params => pages::params::show(self, ui, inner_w),
                                        Page::Mouse => pages::mouse::show(self, ui, inner_w),
                                        Page::Firmware => pages::firmware::show(self, ui, inner_w),
                                        Page::About => pages::about::show(self, ui, inner_w),
                                    }
                                } else {
                                    ui.ctx().request_repaint();
                                }
                            },
                        );
                        ui.add_space(40.0);
                    });
            });

        // 日志浮层（点顶栏状态可开）
        if self.show_log {
            let log_lines = self
                .link
                .state
                .lock()
                .map(|s| s.log.clone())
                .unwrap_or_default();
            let mut open = true;
            egui::Window::new("运行日志")
                .open(&mut open)
                .default_pos(Pos2::new(420.0, 180.0))
                .default_width(520.0)
                .show(ctx, |ui| {
                    for line in log_lines.iter().rev().take(24) {
                        ui.label(egui::RichText::new(line).size(FS_TINY).color(MUTED));
                    }
                });
            self.show_log = open;
        }

        // 轻提示：只在标题栏中间走一行小字（见 titlebar），不再用底部大黑条盖住页面内容
        if let Some(text) = self.toast_probe.clone() {
            self.toast = Some((text, now));
        }
        if let Some((_, at)) = self.toast {
            if now - at > 3.2 {
                self.toast = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
            }
        }

        if busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        if self.apply_at.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
        // 收进托盘后没有鼠标事件驱动，定时醒来轮询托盘菜单；可见时低频唤醒保证托盘点击及时响应
        if self.hidden {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(900));
        }
        // 托盘自检：隐藏后还能不能继续跑帧（决定左键恢复 / 菜单退出会不会失灵）
        if let Some(path) = self.selftest.clone() {
            if self.hide_frames == 0 && self.frames > 5 {
                self.hide_frames = self.frames;
                self.hide_to_tray(ctx);
                // 两秒后模拟「托盘左键」：主线程必须能重新出帧并恢复窗口
                #[cfg(windows)]
                crate::tray::sim_restore_after(2000, ctx.clone());
            } else if self.hide_frames > 0 && now > 3.0 {
                let grew = self.frames.saturating_sub(self.hide_frames);
                let _ = std::fs::write(
                    &path,
                    format!(
                        "hidden={}\nframes_after_restore={}\nrepaint_ok={}\n",
                        self.hidden,
                        grew,
                        grew > 4
                    ),
                );
                self.quit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        // 截图自检：跑够若干帧后抓一张客户区图，然后退出
        self.frames += 1;
        if let Some(path) = self.shot.clone() {
            // 窗口静止时 egui 不会重绘，这里主动要帧，等到 --wait 指定的时间点
            ctx.request_repaint();
            // 窗口尺寸为 0（还没真正显示出来）时抓图会让 eframe 的 read_screen_rgba 崩掉，先等尺寸
            let sized = ctx.screen_rect().width() > 200.0 && ctx.screen_rect().height() > 200.0;
            if now >= self.shot_delay && self.frames > 4 && sized {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
                self.shot_delay = f64::INFINITY;
            }
            let image = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(img) = image {
                write_ppm(&path, &img);
                self.shot = None;
                // 关窗前放行：否则会被「关闭即收进托盘」的拦截吃掉，进程挂住不退出
                self.quit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ctx.request_repaint();
        }
        if note.is_empty() {
            // 首次进入时触发一次状态刷新，保证电量尽快到位
            if self.live.battery < 0 {
                ctx.request_repaint_after(std::time::Duration::from_millis(600));
            }
        }
        let _ = Align2::LEFT_TOP;
    }
}

impl App {
    /// 顶部更新横幅：发现新版本后自动出现，一键下载并静默覆盖安装。
    fn update_banner(&mut self, ui: &mut egui::Ui, width: f32) -> bool {
        use crate::update::Phase;
        let st = self.updater.state();
        let Some(rel) = st.release.clone() else { return false };
        if st.dismissed.as_deref() == Some(rel.version.as_str()) {
            return false;
        }
        if !matches!(
            st.phase,
            Phase::Available | Phase::Downloading | Phase::Ready | Phase::Installing | Phase::Failed
        ) {
            return false;
        }
        if st.phase == Phase::Failed && !st.message.contains("发现新版本") {
            return false;
        }

        let title = match st.phase {
            Phase::Downloading => format!("正在下载 v{}", rel.version),
            Phase::Ready => format!("v{} 已就绪", rel.version),
            Phase::Installing => format!("正在安装 v{}", rel.version),
            Phase::Failed => "更新失败".to_string(),
            _ => format!("发现新版本 v{}", rel.version),
        };
        let sub = match st.phase {
            Phase::Downloading => format!(
                "{:.1} MB / {:.1} MB · 下载完成后自动安装",
                st.received as f64 / 1_048_576.0,
                st.total.max(st.received) as f64 / 1_048_576.0
            ),
            Phase::Ready => "下载完成 · 点击立即安装，安装后自动重启".to_string(),
            Phase::Installing => "安装器即将退出当前程序并覆盖旧版本".to_string(),
            Phase::Failed => st.message.clone(),
            _ => format!(
                "当前 v{} · 一键下载并覆盖安装，板载设置与配置保留",
                crate::update::current_version()
            ),
        };

        let mut update_clicked = false;
        let mut install_clicked = false;
        let mut later_clicked = false;
        egui::Frame::none()
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1.0_f32, BORDER))
            .rounding(round(R_CARD))
            .inner_margin(egui::Margin::symmetric(20.0, 13.0))
            .show(ui, |ui| {
                ui.set_width((width - 42.0).max(320.0));
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        let title_resp = ui.label(
                            egui::RichText::new(title)
                                .size(FS_H2)
                                .color(TEXT)
                                .strong(),
                        );
                        if !rel.notes.is_empty() {
                            let notes: String = rel.notes.chars().take(600).collect();
                            title_resp.on_hover_text(notes);
                        }
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(sub).size(FS_TINY).color(MUTED));
                        if st.phase == Phase::Downloading {
                            ui.add_space(7.0);
                            let frac = if st.total > 0 {
                                (st.received as f32 / st.total as f32).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            let (track, _) =
                                ui.allocate_exact_size(Vec2::new(300.0, 5.0), Sense::hover());
                            ui.painter().rect_filled(track, round(3.0), TRACK);
                            let fill = Rect::from_min_size(
                                track.min,
                                Vec2::new(track.width() * frac, track.height()),
                            );
                            ui.painter().rect_filled(fill, round(3.0), ACCENT);
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        match st.phase {
                            Phase::Available | Phase::Failed => {
                                let text = if st.phase == Phase::Failed {
                                    "重试"
                                } else {
                                    "立即更新"
                                };
                                if button(ui, "upd_now", text, Btn::Primary, 100.0).clicked() {
                                    update_clicked = true;
                                }
                                if button(ui, "upd_later", "稍后", Btn::Ghost, 62.0).clicked() {
                                    later_clicked = true;
                                }
                            }
                            Phase::Ready => {
                                if button(ui, "upd_install", "立即安装", Btn::Primary, 100.0)
                                    .clicked()
                                {
                                    install_clicked = true;
                                }
                            }
                            _ => {}
                        }
                    });
                });
            });

        if update_clicked {
            self.updater.download_async(ui.ctx().clone(), true);
        }
        if install_clicked {
            match self.updater.install() {
                Ok(()) => std::process::exit(0),
                Err(e) => self.toast(format!("安装启动失败：{e}"), ui.input(|i| i.time)),
            }
        }
        if later_clicked {
            self.updater.dismiss(&rel.version);
        }
        true
    }

    fn brand(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
        let mark = Rect::from_min_size(rect.min + Vec2::new(0.0, 5.0), Vec2::splat(34.0));
        ui.painter().rect_filled(mark, round(10.0), accent_soft(28));
        icon(
            ui.painter(),
            Rect::from_center_size(mark.center(), Vec2::splat(19.0)),
            Icon::Mouse,
            ACCENT,
        );
        let name = ui
            .painter()
            .layout(APP_NAME.to_string(), h2_font(), TEXT, f32::INFINITY);
        ui.painter()
            .galley(Pos2::new(mark.max.x + 11.0, rect.min.y + 4.0), name, TEXT);
        let meta = ui.painter().layout(
            "RAPOO VT3S CONSOLE".to_string(),
            f_tiny(),
            FAINT,
            f32::INFINITY,
        );
        ui.painter()
            .galley(Pos2::new(mark.max.x + 12.0, rect.min.y + 25.0), meta, FAINT);
    }

    /// 自绘标题栏：左侧小鼠标图标 + 程序名，右侧最小化/最大化/关闭；整条空白都可拖窗口。
    fn titlebar(&mut self, ctx: &egui::Context) {
        const H: f32 = 36.0;
        const BW: f32 = 46.0;
        let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        egui::TopBottomPanel::top("winbar")
            .exact_height(H)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(0xF3, 0xF3, 0xF4)),
            )
            .show_separator_line(false)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        Pos2::new(rect.min.x, rect.max.y - 0.5),
                        Pos2::new(rect.max.x, rect.max.y - 0.5),
                    ],
                    egui::Stroke {
                        width: 1.0,
                        color: BORDER_SOFT,
                    },
                );

                // 左侧：小鼠标图标 + 程序名
                let mark = Rect::from_center_size(
                    Pos2::new(rect.min.x + 26.0, rect.center().y - 0.5),
                    Vec2::splat(22.0),
                );
                ui.painter().rect_filled(mark, round(6.0), Color32::WHITE);
                ui.painter().rect_stroke(
                    mark,
                    round(6.0),
                    egui::Stroke {
                        width: 1.0,
                        color: BORDER_SOFT,
                    },
                );
                icon(
                    ui.painter(),
                    Rect::from_center_size(mark.center(), Vec2::splat(13.0)),
                    Icon::Mouse,
                    TEXT,
                );
                let name = ui.painter().layout(
                    APP_NAME.to_string(),
                    egui::FontId::proportional(11.5),
                    MUTED,
                    f32::INFINITY,
                );
                let name_y = rect.center().y - name.size().y * 0.5 - 0.5;
                let name_right = name.rect.max.x;
                ui.painter().galley(
                    Pos2::new(mark.max.x + 8.0, name_y),
                    name,
                    MUTED,
                );

                // 轻提示：标题栏中间走一行 11.5px 小字，3.2 秒淡出；不遮挡页面内容
                if let Some((text, at)) = self.toast.clone() {
                    let now = ctx.input(|i| i.time);
                    let age = (now - at).max(0.0);
                    if age <= 3.2 {
                        let fade = ((3.2 - age) / 0.5).clamp(0.0, 1.0);
                        let tone = if text.contains("失败")
                            || text.contains("错误")
                            || text.contains("无法")
                            || text.contains("未连接")
                        {
                            BAD
                        } else {
                            OK
                        };
                        let left = name_right + 22.0;
                        let room = ((rect.max.x - BW * 3.0) - left - 12.0).max(90.0);
                        let color = alpha(tone, (fade * 255.0).round() as u8);
                        let galley = ui.painter().layout(
                            text,
                            egui::FontId::proportional(11.5),
                            color,
                            room,
                        );
                        let x = left + (room - galley.size().x).max(0.0) * 0.5;
                        ui.painter().galley(
                            Pos2::new(x, rect.center().y - galley.size().y * 0.5 - 0.5),
                            galley,
                            color,
                        );
                    }
                }

                // 空白处拖动窗口，双击切换最大化
                let drag = Rect::from_min_max(
                    rect.min,
                    Pos2::new(rect.max.x - BW * 3.0, rect.max.y),
                );
                let bar = ui.interact(drag, Id::new("winbar-drag"), Sense::click_and_drag());
                if bar.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if bar.double_clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                }

                // 右侧三个窗口按钮
                for i in 0..3 {
                    let r = Rect::from_min_size(
                        Pos2::new(rect.max.x - BW * 3.0 + BW * i as f32, rect.min.y),
                        Vec2::new(BW, H),
                    );
                    let resp = ui.interact(r, Id::new(("winbtn", i)), Sense::click());
                    let close = i == 2;
                    if resp.hovered() {
                        let fill = if close {
                            Color32::from_rgb(0xE8, 0x11, 0x23)
                        } else {
                            Color32::from_rgb(0xE7, 0xE8, 0xEB)
                        };
                        ui.painter().rect_filled(r, 0.0, fill);
                    }
                    let fg = if resp.hovered() && close {
                        Color32::WHITE
                    } else {
                        TEXT
                    };
                    let c = r.center();
                    let stroke = egui::Stroke {
                        width: 1.1,
                        color: fg,
                    };
                    match i {
                        0 => {
                            ui.painter().line_segment(
                                [
                                    Pos2::new(c.x - 5.0, c.y + 0.5),
                                    Pos2::new(c.x + 5.0, c.y + 0.5),
                                ],
                                stroke,
                            );
                        }
                        1 => {
                            let sq = Rect::from_center_size(c, Vec2::splat(9.0));
                            ui.painter().rect_stroke(sq, 1.0, stroke);
                        }
                        _ => {
                            for (a, b) in [
                                (Vec2::new(-4.5, -4.5), Vec2::new(4.5, 4.5)),
                                (Vec2::new(4.5, -4.5), Vec2::new(-4.5, 4.5)),
                            ] {
                                ui.painter().line_segment([c + a, c + b], stroke);
                            }
                        }
                    }
                    let resp = match i {
                        0 => resp.on_hover_text("最小化"),
                        1 => resp.on_hover_text(if is_max { "还原" } else { "最大化" }),
                        _ => resp.on_hover_text("收进系统托盘 · 右键托盘图标可退出"),
                    };
                    if resp.clicked() {
                        match i {
                            0 => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                            1 => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max)),
                            _ => self.hide_to_tray(ctx),
                        }
                    }
                }
            });
    }

    /// 收进托盘：窗口隐藏，进程 / HID 读线程 / 托盘电量照常跑。
    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        self.hidden = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    /// 托盘左键或「打开 VT3S HUB」：恢复窗口并聚焦。
    fn restore_window(&mut self, ctx: &egui::Context) {
        self.hidden = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

}

fn h2_font() -> egui::FontId {
    egui::FontId::proportional(16.0)
}

/// 把 egui 抓到的客户区像素写成 PPM（无第三方依赖，便于外部转 PNG 核对）
fn write_ppm(path: &str, img: &egui::ColorImage) {
    let [w, h] = img.size;
    let mut out: Vec<u8> = Vec::with_capacity(w * h * 3 + 32);
    out.extend_from_slice(format!("P6\n{} {}\n255\n", w, h).as_bytes());
    for px in &img.pixels {
        let a = px.to_array();
        out.extend_from_slice(&a[..3]);
    }
    match std::fs::write(path, &out) {
        Ok(_) => eprintln!("[shot] {} ({}x{})", path, w, h),
        Err(e) => eprintln!("[shot] 写入失败：{}", e),
    }
}

fn battery_text(st: &DeviceStatus) -> String {
    if st.battery < 0 {
        "电量 —".to_string()
    } else if st.charging {
        format!("{}% 充电中", st.battery)
    } else {
        format!("{}%", st.battery)
    }
}



