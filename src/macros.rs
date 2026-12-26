#![allow(dead_code)]
//! 改键 / 宏 的执行内核。
//!
//! 设计取舍：VT3S 这块固件的改键寄存器地址至今没有标定出来（官方 A HUB 的改键页
//! 本身也只画不写），所以这里走「驱动侧软件改键」：低级鼠标钩子拿到侧键/中键/滚轮，
//! 命中映射就吞掉原事件，再用 SendInput 发目标按键或宏序列。左/右键只有在你真的给
//! 它配了映射时才拦截，默认全空 → 钩子对系统零影响。
//!
//! 线程模型：
//!   hook 线程  只做「判断 + 投递」，回调里绝不 SendInput，避免钩子超时
//!   play 线程  串行执行按键/宏，可被 stop_all() 打断
//!   toggle 线程 「指派按键切换」的循环播放，松手不打断，再按一次停

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

// ---------------------------------------------------------------- 键码表
#[derive(Clone, Copy)]
pub struct KeyDef {
    pub label: &'static str,
    pub vk: u16,
}

const fn k(label: &'static str, vk: u16) -> KeyDef {
    KeyDef { label, vk }
}

pub const ALPHA: [KeyDef; 26] = [
    k("A", 0x41),
    k("B", 0x42),
    k("C", 0x43),
    k("D", 0x44),
    k("E", 0x45),
    k("F", 0x46),
    k("G", 0x47),
    k("H", 0x48),
    k("I", 0x49),
    k("J", 0x4A),
    k("K", 0x4B),
    k("L", 0x4C),
    k("M", 0x4D),
    k("N", 0x4E),
    k("O", 0x4F),
    k("P", 0x50),
    k("Q", 0x51),
    k("R", 0x52),
    k("S", 0x53),
    k("T", 0x54),
    k("U", 0x55),
    k("V", 0x56),
    k("W", 0x57),
    k("X", 0x58),
    k("Y", 0x59),
    k("Z", 0x5A),
];

pub const DIGITS: [KeyDef; 10] = [
    k("1", 0x31),
    k("2", 0x32),
    k("3", 0x33),
    k("4", 0x34),
    k("5", 0x35),
    k("6", 0x36),
    k("7", 0x37),
    k("8", 0x38),
    k("9", 0x39),
    k("0", 0x30),
];

pub const SYMBOLS: [KeyDef; 62] = [
    k("Esc", 0x1B),
    k("F1", 0x70),
    k("F2", 0x71),
    k("F3", 0x72),
    k("F4", 0x73),
    k("F5", 0x74),
    k("F6", 0x75),
    k("F7", 0x76),
    k("F8", 0x77),
    k("F9", 0x78),
    k("F10", 0x79),
    k("F11", 0x7A),
    k("F12", 0x7B),
    k("PrtSc", 0x2C),
    k("Scroll", 0x91),
    k("Pause", 0x13),
    k("`", 0xC0),
    k("1", 0x31),
    k("2", 0x32),
    k("3", 0x33),
    k("4", 0x34),
    k("5", 0x35),
    k("6", 0x36),
    k("7", 0x37),
    k("8", 0x38),
    k("9", 0x39),
    k("0", 0x30),
    k("-", 0xBD),
    k("=", 0xBB),
    k("Back", 0x08),
    k("Tab", 0x09),
    k("[", 0xDB),
    k("]", 0xDD),
    k("\\", 0xDC),
    k("Caps", 0x14),
    k(";", 0xBA),
    k("'", 0xDE),
    k("Enter", 0x0D),
    k("Shift", 0x10),
    k(",", 0xBC),
    k(".", 0xBE),
    k("/", 0xBF),
    k("Ctrl", 0x11),
    k("Win", 0x5B),
    k("Alt", 0x12),
    k("Space", 0x20),
    k("Menu", 0x5D),
    k("Ins", 0x2D),
    k("Home", 0x24),
    k("PgUp", 0x21),
    k("Del", 0x2E),
    k("End", 0x23),
    k("PgDn", 0x22),
    k("←", 0x25),
    k("↑", 0x26),
    k("→", 0x27),
    k("↓", 0x28),
    k("Num", 0x90),
    k("/", 0x6F),
    k("*", 0x6A),
    k("-", 0x6D),
    k("+", 0x6B),
];

pub const MEDIA: [KeyDef; 18] = [
    k("播放 / 暂停", 0xB3),
    k("停止", 0xB2),
    k("上一曲", 0xB1),
    k("下一曲", 0xB0),
    k("音量 +", 0xAF),
    k("音量 -", 0xAE),
    k("静音", 0xAD),
    k("麦克风静音", 0xAD),
    k("浏览器主页", 0xAC),
    k("搜索", 0xAA),
    k("收藏夹", 0xAB),
    k("刷新", 0xA8),
    k("上一页", 0xA6),
    k("下一页", 0xA7),
    k("计算器", 0xAD),
    k("邮件", 0xAD),
    k("我的电脑", 0xAC),
    k("播放器", 0xB3),
];

pub const MODS: [(&str, u16); 4] = [
    ("Ctrl", 0x11),
    ("Shift", 0x10),
    ("Alt", 0x12),
    ("Win", 0x5B),
];

/// 物理键（与 UI 的八个按钮一一对应）
pub const PHYS: [&str; 8] = [
    "左键", "右键", "中键", "滚轮上", "滚轮下", "前进", "后退", "DPI 键",
];

// ---------------------------------------------------------------- 数据
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    None,
    /// 映射到另一个鼠标键（用 PHYS 的序号表示）
    Mouse(u8),
    /// 单个键盘键
    Key(u16),
    /// 修饰键位图（bit0..3 = Ctrl/Shift/Alt/Win）+ 主键
    Combo { mods: u8, key: u16 },
    /// 宏
    Macro(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Key { vk: u16, down: bool },
    Mouse { btn: u8, down: bool },
    Delay(u32),
    Coord(i32, i32),
}

#[derive(Clone, Debug)]
pub struct Macro {
    pub name: String,
    pub steps: Vec<Step>,
    pub loops: u32,
    pub ignore_delay: bool,
    pub toggle: bool,
    pub on_press: bool,
}

impl Macro {
    pub fn new(name: impl Into<String>) -> Self {
        Macro {
            name: name.into(),
            steps: Vec::new(),
            loops: 1,
            ignore_delay: false,
            toggle: false,
            on_press: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Remap {
    pub acts: [Act; 8],
    pub macros: Vec<Macro>,
    pub enabled: bool,
}

impl Default for Remap {
    fn default() -> Self {
        Remap {
            acts: std::array::from_fn(|_| Act::None),
            macros: vec![Macro::new("宏 1")],
            enabled: false,
        }
    }
}

pub fn state() -> std::sync::MutexGuard<'static, Remap> {
    static S: OnceLock<Mutex<Remap>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(load())).lock().unwrap()
}

// ---------------------------------------------------------------- 存档
fn cfg_path() -> std::path::PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    std::path::PathBuf::from(base).join("VT3S HUB").join("remap.txt")
}

pub fn save() {
    let st = state();
    let mut out = String::new();
    out.push_str(if st.enabled { "enabled 1\n" } else { "enabled 0\n" });
    for (i, a) in st.acts.iter().enumerate() {
        out.push_str(&format!("act {} {}\n", i, fmt_act(a)));
    }
    for (i, m) in st.macros.iter().enumerate() {
        out.push_str(&format!(
            "macro {} {}|{}|{}|{}|{}\n",
            i,
            m.name.replace('|', "/"),
            m.loops,
            m.ignore_delay as u8,
            m.toggle as u8,
            m.on_press as u8
        ));
        for s in &m.steps {
            out.push_str(&format!("step {} {}\n", i, fmt_step(s)));
        }
    }
    let p = cfg_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, out);
}

fn fmt_act(a: &Act) -> String {
    match a {
        Act::None => "none".into(),
        Act::Mouse(n) => format!("mouse {}", n),
        Act::Key(v) => format!("key {}", v),
        Act::Combo { mods, key } => format!("combo {} {}", mods, key),
        Act::Macro(i) => format!("macro {}", i),
    }
}

fn fmt_step(s: &Step) -> String {
    match s {
        Step::Key { vk, down } => format!("key {} {}", vk, *down as u8),
        Step::Mouse { btn, down } => format!("mouse {} {}", btn, *down as u8),
        Step::Delay(ms) => format!("delay {}", ms),
        Step::Coord(x, y) => format!("coord {} {}", x, y),
    }
}

fn parse_act(v: &[&str]) -> Act {
    match v.first().copied() {
        Some("mouse") => Act::Mouse(v.get(1).and_then(|s| s.parse().ok()).unwrap_or(0)),
        Some("key") => Act::Key(v.get(1).and_then(|s| s.parse().ok()).unwrap_or(0)),
        Some("combo") => Act::Combo {
            mods: v.get(1).and_then(|s| s.parse().ok()).unwrap_or(0),
            key: v.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
        },
        Some("macro") => Act::Macro(v.get(1).and_then(|s| s.parse().ok()).unwrap_or(0)),
        _ => Act::None,
    }
}

fn parse_step(v: &[&str]) -> Option<Step> {
    match v.first().copied() {
        Some("key") => Some(Step::Key {
            vk: v.get(1)?.parse().ok()?,
            down: v.get(2).copied() == Some("1"),
        }),
        Some("mouse") => Some(Step::Mouse {
            btn: v.get(1)?.parse().ok()?,
            down: v.get(2).copied() == Some("1"),
        }),
        Some("delay") => Some(Step::Delay(v.get(1)?.parse().ok()?)),
        Some("coord") => Some(Step::Coord(v.get(1)?.parse().ok()?, v.get(2)?.parse().ok()?)),
        _ => None,
    }
}

fn load() -> Remap {
    let mut r = Remap::default();
    let Ok(text) = std::fs::read_to_string(cfg_path()) else {
        return r;
    };
    let mut macros: Vec<Macro> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        match f.first().copied() {
            Some("enabled") => r.enabled = f.get(1).copied() == Some("1"),
            Some("act") => {
                if let Some(i) = f.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    if i < 8 {
                        r.acts[i] = parse_act(&f[2..]);
                    }
                }
            }
            Some("macro") => {
                let head = f.get(2).copied().unwrap_or("宏");
                let p: Vec<&str> = head.split('|').collect();
                let mut m = Macro::new(p.first().copied().unwrap_or("宏"));
                m.loops = p.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
                m.ignore_delay = p.get(2).copied() == Some("1");
                m.toggle = p.get(3).copied() == Some("1");
                m.on_press = p.get(4).copied() != Some("0");
                macros.push(m);
            }
            Some("step") => {
                if let Some(i) = f.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    if let (Some(m), Some(s)) = (macros.get_mut(i), parse_step(&f[2..])) {
                        m.steps.push(s);
                    }
                }
            }
            _ => {}
        }
    }
    if !macros.is_empty() {
        r.macros = macros;
    }
    // 宏索引越界的安全网
    for a in r.acts.iter_mut() {
        if let Act::Macro(i) = a {
            if *i >= r.macros.len() {
                *a = Act::None;
            }
        }
    }
    r
}

// ---------------------------------------------------------------- 执行
const SIG: usize = 0x5654_3353; // 'VT3S'，给注入事件打标，钩子据此跳过

#[repr(C)]
#[derive(Clone, Copy)]
struct MouseInput {
    dx: i32,
    dy: i32,
    data: u32,
    flags: u32,
    time: u32,
    extra: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct KeyInput {
    vk: u16,
    scan: u16,
    flags: u32,
    time: u32,
    extra: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
union InputU {
    mi: MouseInput,
    ki: KeyInput,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Input {
    typ: u32,
    u: InputU,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
struct Msll {
    pt: Point,
    data: u32,
    flags: u32,
    time: u32,
    extra: usize,
}
#[repr(C)]
struct Kbdll {
    vk: u32,
    scan: u32,
    flags: u32,
    time: u32,
    extra: usize,
}
#[repr(C)]
struct Msg {
    hwnd: isize,
    msg: u32,
    w: usize,
    l: isize,
    time: u32,
    pt: Point,
    private: u32,
}

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(id: i32, proc: usize, hmod: isize, tid: u32) -> isize;
    fn CallNextHookEx(h: isize, code: i32, w: usize, l: isize) -> isize;
    fn UnhookWindowsHookEx(h: isize) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn SendInput(n: u32, inputs: *const Input, size: i32) -> u32;
}

fn key_input(vk: u16, up: bool) -> Input {
    Input {
        typ: 1,
        u: InputU {
            ki: KeyInput {
                vk,
                scan: 0,
                flags: if up { 2 } else { 0 },
                time: 0,
                extra: SIG,
            },
        },
    }
}

fn mouse_input(flags: u32, data: u32) -> Input {
    Input {
        typ: 0,
        u: InputU {
            mi: MouseInput {
                dx: 0,
                dy: 0,
                data,
                flags,
                time: 0,
                extra: SIG,
            },
        },
    }
}

fn send(list: &[Input]) {
    unsafe {
        SendInput(list.len() as u32, list.as_ptr(), std::mem::size_of::<Input>() as i32);
    }
}

fn tap_key(vk: u16) {
    send(&[key_input(vk, false), key_input(vk, true)]);
}

/// 鼠标键序号 → 事件标志（PHYS 的 0..4）
fn mouse_flags(btn: u8, down: bool) -> Option<(u32, u32)> {
    match (btn, down) {
        (0, true) => Some((0x0002, 0)),
        (0, false) => Some((0x0004, 0)),
        (1, true) => Some((0x0008, 0)),
        (1, false) => Some((0x0010, 0)),
        (2, true) => Some((0x0020, 0)),
        (2, false) => Some((0x0040, 0)),
        (3, true) => Some((0x0800, 120)),
        (3, false) => Some((0x0800, 120)),
        (4, true) => Some((0x0800, (-120i32) as u32)),
        (4, false) => Some((0x0800, (-120i32) as u32)),
        (5, true) => Some((0x0080, 2)),
        (5, false) => Some((0x0100, 2)),
        (6, true) => Some((0x0080, 1)),
        (6, false) => Some((0x0100, 1)),
        _ => None,
    }
}

fn tap_mouse(btn: u8) {
    if btn == 3 || btn == 4 {
        let d = if btn == 3 { 120u32 } else { (-120i32) as u32 };
        send(&[mouse_input(0x0800, d)]);
        return;
    }
    if let Some((f, d)) = mouse_flags(btn, true) {
        send(&[mouse_input(f, d)]);
    }
    if let Some((f, d)) = mouse_flags(btn, false) {
        send(&[mouse_input(f, d)]);
    }
}

fn run_act(a: &Act) {
    match a {
        Act::None => {}
        Act::Mouse(n) => tap_mouse(*n),
        Act::Key(vk) => tap_key(*vk),
        Act::Combo { mods, key } => {
            let mut downs: Vec<Input> = Vec::new();
            for (i, (_, vk)) in MODS.iter().enumerate() {
                if mods & (1 << i) != 0 {
                    downs.push(key_input(*vk, false));
                }
            }
            send(&downs);
            send(&[key_input(*key, false), key_input(*key, true)]);
            let mut ups: Vec<Input> = Vec::new();
            for (i, (_, vk)) in MODS.iter().enumerate().rev() {
                if mods & (1 << i) != 0 {
                    ups.push(key_input(*vk, true));
                }
            }
            send(&ups);
        }
        Act::Macro(i) => play_macro(*i),
    }
}

static STOP: AtomicBool = AtomicBool::new(false);
static TOGGLE_BITS: AtomicU64 = AtomicU64::new(0);
static HOOKS_ON: AtomicBool = AtomicBool::new(false);

pub fn stop_all() {
    STOP.store(true, Ordering::SeqCst);
    TOGGLE_BITS.store(0, Ordering::SeqCst);
}

/// 播放一个宏；阻塞到放完，但每步都检查 STOP。
pub fn play_macro(i: usize) {
    let mac = {
        let st = state();
        st.macros.get(i).cloned()
    };
    let Some(m) = mac else { return };
    play_steps(&m);
}

fn play_steps(m: &Macro) {
    let loops = m.loops.clamp(1, 999);
    STOP.store(false, Ordering::SeqCst);
    for _ in 0..loops {
        for s in &m.steps {
            if STOP.load(Ordering::SeqCst) {
                return;
            }
            match s {
                Step::Key { vk, down } => send(&[key_input(*vk, !*down)]),
                Step::Mouse { btn, down } => {
                    if let Some((f, d)) = mouse_flags(*btn, *down) {
                        send(&[mouse_input(f, d)]);
                    }
                }
                Step::Delay(ms) => {
                    let d = if m.ignore_delay { 8 } else { (*ms).clamp(1, 10_000) };
                    std::thread::sleep(std::time::Duration::from_millis(d as u64));
                }
                Step::Coord(x, y) => {
                    let (w, h) = screen_size();
                    if w > 0 && h > 0 {
                        let ax = (*x).clamp(0, w - 1) as f32 / (w - 1) as f32 * 65535.0;
                        let ay = (*y).clamp(0, h - 1) as f32 / (h - 1) as f32 * 65535.0;
                        let mut inp = mouse_input(0x8001, 0);
                        inp.u.mi.dx = ax as i32;
                        inp.u.mi.dy = ay as i32;
                        send(&[inp]);
                    }
                }
            }
        }
    }
}

fn screen_size() -> (i32, i32) {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(i: i32) -> i32;
    }
    unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) }
}

/// 当前光标位置（宏里的「坐标」步就是抓这个）
pub fn cursor_pos() -> (i32, i32) {
    #[repr(C)]
    struct P {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetCursorPos(p: *mut P) -> i32;
    }
    let mut p = P { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

// ---------------------------------------------------------------- 钩子
static REC_ON: AtomicBool = AtomicBool::new(false);
static REC: Mutex<Vec<Step>> = Mutex::new(Vec::new());
static PLAY_Q: OnceLock<(Mutex<VecDeque<Act>>, Condvar)> = OnceLock::new();

fn queue() -> &'static (Mutex<VecDeque<Act>>, Condvar) {
    PLAY_Q.get_or_init(|| (Mutex::new(VecDeque::new()), Condvar::new()))
}

fn post(a: Act) {
    let (m, cv) = queue();
    m.lock().unwrap().push_back(a);
    cv.notify_one();
}

fn phys_index(msg: u32, data: u32) -> Option<(usize, bool)> {
    let down = matches!(msg, 0x0201 | 0x0207 | 0x020B | 0x020A);
    match msg {
        0x0201 | 0x0202 => Some((0, down)),
        0x0204 | 0x0205 => Some((1, down)),
        0x0207 | 0x0208 => Some((2, down)),
        0x020A => {
            let d = ((data >> 16) as i16) as i32;
            Some((if d > 0 { 3 } else { 4 }, true))
        }
        0x020B | 0x020C => {
            let x = (data >> 16) & 0xFFFF;
            Some((if x == 2 { 6 } else { 5 }, down))
        }
        _ => None,
    }
}

unsafe extern "system" fn mouse_proc(code: i32, w: usize, l: isize) -> isize {
    if code >= 0 {
        let info = &*(l as *const Msll);
        if info.extra != SIG {
            if let Some((idx, down)) = phys_index(w as u32, info.data) {
                if REC_ON.load(Ordering::SeqCst) {
                    REC.lock().unwrap().push(Step::Mouse {
                        btn: idx as u8,
                        down,
                    });
                    return CallNextHookEx(0, code, w, l);
                }
                let act = {
                    let st = state();
                    if st.enabled {
                        st.acts.get(idx).cloned().unwrap_or(Act::None)
                    } else {
                        Act::None
                    }
                };
                // 滚轮/按键的「抬起」不重复触发，只吞掉成对事件
                if act != Act::None {
                    if down {
                        post(act);
                    }
                    return 1;
                }
            }
        }
    }
    CallNextHookEx(0, code, w, l)
}

unsafe extern "system" fn key_proc(code: i32, w: usize, l: isize) -> isize {
    if code >= 0 && REC_ON.load(Ordering::SeqCst) {
        let info = &*(l as *const Kbdll);
        if info.extra != SIG {
            // 0x0100 WM_KEYDOWN / 0x0101 WM_KEYUP / 0x0104 WM_SYSKEYDOWN / 0x0105 WM_SYSKEYUP
            let down = matches!(w as u32, 0x0100 | 0x0104);
            let up = matches!(w as u32, 0x0101 | 0x0105);
            if down || up {
                REC.lock().unwrap().push(Step::Key {
                    vk: info.vk as u16,
                    down,
                });
            }
        }
    }
    CallNextHookEx(0, code, w, l)
}

/// 装钩子 + 起播放线程（幂等）。
pub fn start() {
    if HOOKS_ON.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        unsafe {
            // WH_MOUSE_LL = 14, WH_KEYBOARD_LL = 13
            SetWindowsHookExW(14, mouse_proc as *const () as usize, 0, 0);
            SetWindowsHookExW(13, key_proc as *const () as usize, 0, 0);
            let mut msg: Msg = std::mem::zeroed();
            while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    });
    std::thread::spawn(|| loop {
        let act = {
            let (m, cv) = queue();
            let mut q = m.lock().unwrap();
            while q.is_empty() {
                q = cv.wait(q).unwrap();
            }
            q.pop_front().unwrap()
        };
        run_act(&act);
    });
}

pub fn set_enabled(on: bool) {
    {
        let mut st = state();
        st.enabled = on;
    }
    save();
}

pub fn is_enabled() -> bool {
    state().enabled
}

// ---------------------------------------------------------------- 录制
pub fn start_record() {
    start();
    REC.lock().unwrap().clear();
    REC_ON.store(true, Ordering::SeqCst);
}

pub fn stop_record() -> Vec<Step> {
    REC_ON.store(false, Ordering::SeqCst);
    REC.lock().unwrap().clone()
}

pub fn recording() -> bool {
    REC_ON.load(Ordering::SeqCst)
}

pub fn record_len() -> usize {
    REC.lock().unwrap().len()
}

pub fn record_take() -> Vec<Step> {
    std::mem::take(&mut *REC.lock().unwrap())
}

pub fn push_step(i: usize, s: Step) {
    let mut st = state();
    if let Some(m) = st.macros.get_mut(i) {
        m.steps.push(s);
    }
    drop(st);
    save();
}

pub fn remove_step(i: usize, at: usize) {
    let mut st = state();
    if let Some(m) = st.macros.get_mut(i) {
        if at < m.steps.len() {
            m.steps.remove(at);
        }
    }
    drop(st);
    save();
}

pub fn toggle_play(i: usize) {
    let bit = 1u64 << (i.min(63) as u32);
    let on = TOGGLE_BITS.fetch_xor(bit, Ordering::SeqCst) & bit == 0;
    if !on {
        return;
    }
    std::thread::spawn(move || {
        let bit = 1u64 << (i.min(63) as u32);
        while TOGGLE_BITS.load(Ordering::SeqCst) & bit != 0 {
            let mac = {
                let st = state();
                st.macros.get(i).cloned()
            };
            if let Some(m) = mac {
                if m.steps.is_empty() {
                    break;
                }
                play_steps(&m);
            } else {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(24));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn act_roundtrip() {
        for a in [
            Act::None,
            Act::Mouse(5),
            Act::Key(0x41),
            Act::Combo { mods: 0b0101, key: 0x43 },
            Act::Macro(2),
        ] {
            let s = fmt_act(&a);
            let f: Vec<&str> = s.split_whitespace().collect();
            assert_eq!(parse_act(&f), a, "{s}");
        }
    }

    #[test]
    fn step_roundtrip() {
        for s in [
            Step::Key { vk: 0x41, down: true },
            Step::Mouse { btn: 5, down: false },
            Step::Delay(120),
            Step::Coord(880, 512),
        ] {
            let t = fmt_step(&s);
            let f: Vec<&str> = t.split_whitespace().collect();
            assert_eq!(parse_step(&f).as_ref(), Some(&s), "{t}");
        }
    }

    #[test]
    fn phys_table_is_complete() {
        assert_eq!(PHYS.len(), 8);
        assert_eq!(ALPHA.len(), 26);
        assert_eq!(DIGITS.len(), 10);
        assert!(SYMBOLS.iter().any(|k| k.label == "Esc"));
    }
}
