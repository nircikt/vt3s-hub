//! 设备工作线程 —— HID 操作全部在这一条线程里串行执行，UI 永不阻塞。
//!
//! UI 只做两件事：往 channel 里投 Job、读共享状态。每次 Job 结束都会
//! request_repaint，所以界面只在真的有新数据时才重绘。
use crate::hid::{self, Hid};
use crate::model::{DeviceStatus, Settings, Snap};
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};

/// 上次读到的电量缓存：开机/刚启动时状态广播要等 1~3 秒才来，
/// 先用缓存把界面填上，首包到达后立即覆盖，避免一打开就是「电量 —」。
pub fn cache_path() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .map(|p| p.join("VT3S HUB").join("last-status.txt"))
}

pub fn load_cached_status() -> Option<(i32, bool, String)> {
    // 上次退出时可能正好在重写缓存（截断→写入），读一次拿到空文件就重试，
    // 避免启动瞬间把「读取中」带上屏。
    for _ in 0..3 {
        if let Some(v) = read_cached_once(cache_path()) {
            return Some(v);
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    // 还是读不出来（旧版本写了一半就被杀掉，留下半截文件）：退到 .bak。
    // .bak 也是「写完整才 rename」，所以内容一定是完整的。
    read_cached_once(cache_path().map(|p| p.with_extension("bak")))
}

fn read_cached_once(path: Option<std::path::PathBuf>) -> Option<(i32, bool, String)> {
    let text = std::fs::read_to_string(path?).ok()?;
    let mut battery = -1i32;
    let mut charging = false;
    let mut connection = String::new();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("battery=") {
            battery = v.trim().parse().ok()?;
        } else if let Some(v) = line.strip_prefix("charging=") {
            charging = v.trim() == "1";
        } else if let Some(v) = line.strip_prefix("connection=") {
            connection = v.trim().to_string();
        }
    }
    if (0..=100).contains(&battery) {
        Some((battery, charging, connection))
    } else {
        None
    }
}

pub fn save_cached_status(battery: i32, charging: bool, connection: &str) {
    if !(0..=100).contains(&battery) {
        return;
    }
    let Some(path) = cache_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // 原子替换：先写 .tmp 再 rename，别的进程不会读到半截文件。
    let tmp = path.with_extension("tmp");
    let body = format!(
        "battery={battery}\ncharging={}\nconnection={connection}\n",
        if charging { 1 } else { 0 }
    );
    if std::fs::write(&tmp, &body).is_ok() && std::fs::rename(&tmp, &path).is_ok() {
        // 再留一份 .bak：主文件哪天被截断（断电/被杀），下次启动还能拿到电量
        let bak = path.with_extension("bak");
        let btmp = path.with_extension("baktmp");
        if std::fs::write(&btmp, &body).is_ok() {
            let _ = std::fs::rename(&btmp, &bak);
        }
    }
}

pub enum Job {
    Connect,
    Refresh,
    Apply(Settings),
    SwitchGroup(i32),
    #[allow(dead_code)]
    Probe(u8, u8, u8),
}

#[derive(Default)]
pub struct LinkState {
    pub connected: bool,
    pub pid: u16,
    pub snap: Option<Snap>,
    pub error: Option<String>,
    pub last_action: String,
    pub log: Vec<String>,
    /// 每次成功 open 自增，UI 用它判断要不要把快照灌进编辑区
    pub epoch: u64,
}

impl LinkState {
    pub fn push(&mut self, line: impl Into<String>) {
        let line = line.into();
        // 设了 VT3S_LOG 就把日志同步落盘，方便在无人值守时取证
        if let Ok(path) = std::env::var("VT3S_LOG") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(f, "{}", line);
            }
        }
        self.log.push(line);
        if self.log.len() > 60 {
            self.log.remove(0);
        }
    }
}

pub struct DevLink {
    tx: Sender<Job>,
    pub state: Arc<Mutex<LinkState>>,
    pub status: Arc<Mutex<DeviceStatus>>,
    pub busy: Arc<AtomicBool>,
}

impl DevLink {
    pub fn new(ctx: egui::Context) -> DevLink {
        let (tx, rx) = channel::<Job>();
        let state = Arc::new(Mutex::new(LinkState::default()));
        let mut seed = DeviceStatus::default();
        if let Some((battery, charging, connection)) = load_cached_status() {
            seed.battery = battery;
            seed.charging = charging;
            if !connection.is_empty() {
                seed.connection = connection;
            }
        }
        let status = Arc::new(Mutex::new(seed));
        let busy = Arc::new(AtomicBool::new(false));

        let st = state.clone();
        let status_arc = status.clone();
        let busy_arc = busy.clone();
        std::thread::spawn(move || worker(rx, st, status_arc, busy_arc, ctx));

        DevLink {
            tx,
            state,
            status,
            busy,
        }
    }

    pub fn send(&self, job: Job) {
        let _ = self.tx.send(job);
    }

    #[allow(dead_code)]
    pub fn log(&self, line: impl Into<String>) {
        if let Ok(mut s) = self.state.lock() {
            s.push(line);
        }
    }

    pub fn snapshot(&self) -> Option<Snap> {
        self.state.lock().ok().and_then(|s| s.snap.clone())
    }

    pub fn live(&self) -> DeviceStatus {
        self.status
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}

fn worker(
    rx: Receiver<Job>,
    state: Arc<Mutex<LinkState>>,
    status: Arc<Mutex<DeviceStatus>>,
    busy: Arc<AtomicBool>,
    ctx: egui::Context,
) {
    let mut bridge: Option<Hid> = None;
    let mut status_alive: Option<Arc<AtomicBool>> = None;

    loop {
        // 空闲 2.5 秒且未连上设备时自动重连（A HUB 抢占端点会让首次 open 失败）
        let job = match rx.recv_timeout(std::time::Duration::from_millis(2500)) {
            Ok(job) => job,
            Err(RecvTimeoutError::Timeout) => {
                if bridge.is_none() {
                    Job::Connect
                } else {
                    // 快照读失败时（设备忙/被 A HUB 抢占）不要停在空界面，隔一会再读
                    let need = state.lock().map(|s| s.snap.is_none()).unwrap_or(false);
                    if need {
                        Job::Refresh
                    } else {
                        continue;
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        };
        busy.store(true, Ordering::Relaxed);
        match job {
            Job::Connect => {
                if let Some(flag) = status_alive.take() {
                    flag.store(false, Ordering::Relaxed);
                }
                bridge = None;
                match Hid::open() {
                    Ok(dev) => {
                        let pid = dev.pid;
                        // 先标记已连接，界面立刻从「未连接」切到设备状态，再补电量
                        if let Ok(mut s) = state.lock() {
                            s.connected = true;
                            s.pid = pid;
                            s.error = None;
                            s.epoch += 1;
                            s.push(format!("已连接 PID {:04X}（VID 24AE）", pid));
                        }
                        ctx.request_repaint();
                        // 连续下发解锁帧会让设备停止广播 0x07，所以连接阶段不写控制端点：
                        // 状态线程只挂 IRP 等设备的下一个广播（约 1~2 秒），首屏电量用上次缓存顶上。
                        if let Some(path) = dev.status_path.clone() {
                            let flag = Arc::new(AtomicBool::new(true));
                            let flag2 = flag.clone();
                            let out = status.clone();
                            let ctx2 = ctx.clone();
                            hid::spawn_status_reader(path, out, flag2, move || ctx2.request_repaint());
                            status_alive = Some(flag);
                        }
                        bridge = Some(dev);
                        refresh(&bridge, &state, &status);
                    }
                    Err(e) => {
                        if let Ok(mut s) = state.lock() {
                            s.connected = false;
                            s.pid = 0;
                            s.snap = None;
                            s.error = Some(e.clone());
                            // 断开后不能继续显示上次缓存电量，否则用户会以为鼠标仍在线。
                            if let Ok(mut st) = status.lock() {
                                st.battery = -1;
                                st.charging = false;
                                st.connection = "未连接".into();
                            }
                            s.push(format!("连接失败：{}", e));
                        }
                    }
                }
            }
            Job::Refresh => refresh(&bridge, &state, &status),
            Job::Apply(settings) => {
                let mut outcome: Result<String, String> = Err("设备未连接".into());
                if let Some(dev) = bridge.as_ref() {
                    if let Ok(guard) = state.lock() {
                        if let Some(snap) = guard.snap.clone() {
                            drop(guard);
                            outcome = apply(dev, &snap, &status, &settings);
                        }
                    }
                    refresh(&bridge, &state, &status);
                }
                if let Ok(mut s) = state.lock() {
                    match outcome {
                        Ok(msg) => {
                            s.last_action = msg.clone();
                            s.error = None;
                            s.push(msg);
                        }
                        Err(e) => {
                            s.last_action = e.clone();
                            s.error = Some(e.clone());
                            s.push(format!("写入失败：{}", e));
                        }
                    }
                }
            }
            Job::SwitchGroup(group) => {
                if let Some(dev) = bridge.as_ref() {
                    match dev.switch_group(group) {
                        Ok(()) => {
                            if let Ok(mut s) = state.lock() {
                                s.push(format!("已切换到配置组 {}", group + 1));
                            }
                            refresh(&bridge, &state, &status);
                        }
                        Err(e) => {
                            if let Ok(mut s) = state.lock() {
                                s.error = Some(e.clone());
                                s.push(format!("切换配置组失败：{}", e));
                            }
                        }
                    }
                }
            }
            Job::Probe(bank, addr, len) => {
                if let Some(dev) = bridge.as_ref() {
                    let text = match dev.read(bank, addr, len as usize) {
                        Ok(bytes) => format!(
                            "读 {:02X}:{:02X} × {} → {}",
                            bank,
                            addr,
                            len,
                            bytes
                                .iter()
                                .map(|b| format!("{:02X}", b))
                                .collect::<Vec<_>>()
                                .join(" ")
                        ),
                        Err(e) => format!("读 {:02X}:{:02X} 失败：{}", bank, addr, e),
                    };
                    if let Ok(mut s) = state.lock() {
                        s.push(text);
                    }
                }
            }
        }
        busy.store(false, Ordering::Relaxed);
        ctx.request_repaint();
    }
}

fn refresh(bridge: &Option<Hid>, state: &Arc<Mutex<LinkState>>, status: &Arc<Mutex<DeviceStatus>>) {
    let Some(dev) = bridge.as_ref() else {
        return;
    };
    // 官方 A HUB 同时读写同一端点时会偶发「设备忙」，快照读失败就地重试几次
    let mut attempt = 0;
    let mut result = dev.snapshot();
    while result.is_err() && attempt < 2 {
        attempt += 1;
        std::thread::sleep(std::time::Duration::from_millis(120 + attempt * 120));
        result = dev.snapshot();
    }
    match result {
        Ok((snap, reg_status)) => {
            if let Ok(mut s) = state.lock() {
                s.connected = true;
                s.error = None;
                s.snap = Some(snap);
            }
            if let Ok(mut st) = status.lock() {
                // 寄存器值兜底；状态广播线程会持续刷新电池与链路
                if st.battery < 0 {
                    st.battery = -1;
                }
                st.dpi_slot = reg_status.dpi_slot;
                if st.dpi_x == 0 {
                    st.dpi_x = reg_status.dpi_x;
                }
                if st.dpi_y == 0 {
                    st.dpi_y = reg_status.dpi_y;
                }
            }
        }
        Err(e) => {
            if let Ok(mut s) = state.lock() {
                s.error = Some(e.clone());
                s.push(format!("刷新失败：{}", e));
            }
        }
    }
}

fn apply(
    dev: &Hid,
    snap: &Snap,
    status: &Arc<Mutex<DeviceStatus>>,
    settings: &Settings,
) -> Result<String, String> {
    settings.validate()?;
    let bank = snap.bank;
    let updates = settings.build_updates(snap);
    let total = updates.len();
    for (addr, data) in &updates {
        dev.write(bank, *addr, data)
            .map_err(|e| format!("配置项 {:02X}:{:02X} → {}", bank, addr, e))?;
    }
    if settings.rf_protocol != snap.rf_protocol {
        dev.write(0x00, 0x60, &[settings.rf_protocol])
            .map_err(|e| format!("通讯协议 00:60 → {}", e))?;
    }
    if let Ok(mut st) = status.lock() {
        st.dpi_slot = settings.active_index as i32;
        if let Some(slot) = settings.slots.get(settings.active_index) {
            st.dpi_x = slot.x as i32;
            st.dpi_y = slot.y as i32;
        }
    }
    Ok(if total == 0 {
        "没有需要写入的差异".to_string()
    } else {
        format!("已写入 {} 项并全部回读校验通过", total)
    })
}
