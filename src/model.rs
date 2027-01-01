//! 设备数据模型 —— 寄存器布局与官网 A HUB / 既有 VT3S Tuner 完全一致。
//!
//! 配置组 bank = 0x08 + 4 × group（group 0..2），组指针在 0x01:0x0C。
//! 写入依赖链（顺序不能乱）：
//!   DPI 表 X(0x88) → DPI 表 Y(0xC8) → 档位数(0x96) → 当前档位(0x98) →
//!   回报率(0x80) → 其余单字节 → 性能块(0xDC) → 全局通讯协议(0x00:0x60)

pub const MIN_DPI: u16 = 50;
pub const MAX_DPI: u16 = 26000;
pub const MAX_SLOTS: usize = 7;

/// 回报率码表（真机实测值）
pub const POLLING_CODES: [(u8, u16); 7] = [
    (0x08, 125),
    (0x04, 250),
    (0x02, 500),
    (0x01, 1000),
    (0x84, 2000),
    (0x82, 4000),
    (0x81, 8000),
];

/// 按键扫描率（0x81）：官方 UI 不暴露，固件已消费 keyscan
pub const SCAN_CODES: [(u8, u16); 4] = [(3, 1000), (4, 2000), (5, 4000), (6, 8000)];

pub fn polling_to_hz(code: u8) -> u16 {
    POLLING_CODES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, hz)| *hz)
        .unwrap_or(0)
}

pub fn hz_to_polling(hz: u16) -> u8 {
    POLLING_CODES
        .iter()
        .find(|(_, h)| *h == hz)
        .map(|(c, _)| *c)
        .unwrap_or(0)
}

/// 官方 A HUB 性能模式（0xDC[0] 取值 0..5）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerfMode {
    Office = 0,
    Balanced = 1,
    Firepower = 2,
    Supercore = 3,
    CompeteSupercore = 4,
    FierceCompete = 5,
}

impl PerfMode {
    pub const ALL: [PerfMode; 6] = [
        PerfMode::Office,
        PerfMode::Balanced,
        PerfMode::Firepower,
        PerfMode::Supercore,
        PerfMode::CompeteSupercore,
        PerfMode::FierceCompete,
    ];

    pub fn from_code(code: u8) -> Option<PerfMode> {
        match code {
            0 => Some(PerfMode::Office),
            1 => Some(PerfMode::Balanced),
            2 => Some(PerfMode::Firepower),
            3 => Some(PerfMode::Supercore),
            4 => Some(PerfMode::CompeteSupercore),
            5 => Some(PerfMode::FierceCompete),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PerfMode::Office => "办公模式",
            PerfMode::Balanced => "均衡模式",
            PerfMode::Firepower => "火力模式",
            PerfMode::Supercore => "超核模式",
            PerfMode::CompeteSupercore => "竞技超核模式",
            PerfMode::FierceCompete => "狂暴竞技模式",
        }
    }

    pub fn en(self) -> &'static str {
        match self {
            PerfMode::Office => "Office",
            PerfMode::Balanced => "Low Power",
            PerfMode::Firepower => "High Performance",
            PerfMode::Supercore => "Supercore",
            PerfMode::CompeteSupercore => "Corded Gaming",
            PerfMode::FierceCompete => "Corded Gaming",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            PerfMode::Office => "轻松办公，长效续航",
            PerfMode::Balanced => "游戏娱乐，开心无虑",
            PerfMode::Firepower => "电竞游戏，轻松拿捏",
            PerfMode::Supercore => "超核电竞，微秒响应",
            PerfMode::CompeteSupercore => "≥10K EPS 引擎扫描帧速率，全速竞技",
            PerfMode::FierceCompete => "≥20K EPS 引擎扫描帧速率，疾速扫描",
        }
    }

    /// 与官方 A HUB 一致的回报率档位限制：125/250 → 0..1；500 → 0..2；
    /// 1000/2000 → 0..5；4000/8000 → 3..5
    pub fn allowed_for_polling(polling_hz: u16) -> (u8, u8) {
        match polling_hz {
            125 | 250 => (0, 1),
            500 => (0, 2),
            1000 | 2000 => (0, 5),
            _ => (3, 5),
        }
    }
}

pub fn lod_mm(code: u8) -> f32 {
    (code as f32 + 9.0) / 10.0
}

pub fn code_from_lod_mm(mm: f32) -> u8 {
    ((mm * 10.0 - 9.0).round() as i32).clamp(1, 11) as u8
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DpiSlot {
    pub x: u16,
    pub y: u16,
}

impl Default for DpiSlot {
    fn default() -> Self {
        DpiSlot { x: 800, y: 800 }
    }
}

#[derive(Clone, Debug)]
pub struct DeviceStatus {
    pub connection: String,
    pub dpi_slot: i32,
    pub dpi_x: i32,
    pub dpi_y: i32,
    pub battery: i32,
    pub charging: bool,
}

impl Default for DeviceStatus {
    fn default() -> Self {
        DeviceStatus {
            connection: "未连接".into(),
            dpi_slot: -1,
            dpi_x: 0,
            dpi_y: 0,
            battery: -1,
            charging: false,
        }
    }
}

#[derive(Clone)]
pub struct Snap {
    pub fw_version: String,
    pub receiver_fw_version: String,
    pub receiver_usb_version: String,
    pub active_group: i32,
    pub bank: u8,
    #[allow(dead_code)]
    pub pid: u16,
    pub dpi_table_x: Vec<u8>,
    pub dpi_table_y: Vec<u8>,
    pub polling_code: u8,
    pub key_scan_rate: u8,
    pub lod_code: u8,
    pub motion_sync: u8,
    pub slot_count_raw: u8,
    pub active_index: u8,
    pub debounce_raw: u8,
    pub lift_delay_raw: u8,
    pub sleep_minutes: u8,
    pub linear_ripple: u8,
    pub sensor_angle: u8,
    pub glass_mode: u8,
    pub rf_strength: u8,
    pub low_battery_warn: u8,
    pub rf_protocol: u8,
    pub performance_blob: [u8; 7],
}

impl Default for Snap {
    fn default() -> Self {
        Snap {
            fw_version: String::new(),
            receiver_fw_version: String::new(),
            receiver_usb_version: String::new(),
            active_group: 1,
            bank: 0x0C,
            pid: 0,
            dpi_table_x: vec![],
            dpi_table_y: vec![],
            polling_code: 0x01,
            key_scan_rate: 0x03,
            lod_code: 0x01,
            motion_sync: 0,
            slot_count_raw: 0x03,
            active_index: 0,
            debounce_raw: 4,
            lift_delay_raw: 2,
            sleep_minutes: 0xFF,
            linear_ripple: 0x03,
            sensor_angle: 0,
            glass_mode: 0,
            rf_strength: 1,
            low_battery_warn: 1,
            rf_protocol: 0,
            performance_blob: [0, 0, 1, 4, 4, 4, 3],
        }
    }
}

impl Snap {
    pub fn set_single(&mut self, key: &str, v: u8) {
        match key {
            "polling" => self.polling_code = v,
            "scan" => self.key_scan_rate = v,
            "lod" => self.lod_code = v,
            "motion_sync" => self.motion_sync = v,
            "active_index" => self.active_index = v,
            "debounce" => self.debounce_raw = v,
            "lift_delay" => self.lift_delay_raw = v,
            "sleep" => self.sleep_minutes = v,
            "corrections" => self.linear_ripple = v,
            "angle" => self.sensor_angle = v,
            "glass" => self.glass_mode = v,
            "rf_strength" => self.rf_strength = v,
            "low_battery" => self.low_battery_warn = v,
            _ => {}
        }
    }

    pub fn slot_count(&self) -> usize {
        ((self.slot_count_raw as usize) + 1).clamp(1, MAX_SLOTS)
    }

    pub fn slots(&self) -> Vec<DpiSlot> {
        let n = self.slot_count();
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let x = self
                .dpi_table_x
                .get(i * 2..i * 2 + 2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .unwrap_or(800);
            let y = self
                .dpi_table_y
                .get(i * 2..i * 2 + 2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .unwrap_or(x);
            out.push(DpiSlot { x, y });
        }
        out
    }
}

/// 可编辑设置（UI 侧的草稿）
#[derive(Clone, Debug)]
pub struct Settings {
    pub slots: Vec<DpiSlot>,
    pub active_index: usize,
    pub polling_hz: u16,
    pub key_scan_hz: u16,
    pub lod_code: u8,
    pub motion_sync: bool,
    pub linear_correction: bool,
    pub ripple_correction: bool,
    /// 传感器角度，单位 0.1°（固件寄存器是整度，写入时四舍五入到最近的整度）。
    pub sensor_angle_x10: i32,
    pub glass_mode: bool,
    pub debounce_raw: u8,
    pub lift_delay_raw: u8,
    pub sleep_minutes: u8,
    pub rf_strength: u8,
    pub rf_protocol: u8,
    pub low_battery_warn: bool,
    pub performance_blob: [u8; 7],
    pub active_group: i32,
    pub perf_mode: Option<PerfMode>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            slots: vec![DpiSlot::default()],
            active_index: 0,
            polling_hz: 1000,
            key_scan_hz: 1000,
            lod_code: 1,
            motion_sync: false,
            linear_correction: false,
            ripple_correction: false,
            sensor_angle_x10: 0,
            glass_mode: false,
            debounce_raw: 4,
            lift_delay_raw: 2,
            sleep_minutes: 0xFF,
            rf_strength: 1,
            rf_protocol: 0,
            low_battery_warn: true,
            performance_blob: [0, 0, 1, 4, 4, 4, 3],
            active_group: 1,
            perf_mode: None,
        }
    }
}

/// 角度按 0.1° 存，但固件只有整度：比较时按整度对齐，
/// 否则 1.1° 与板载 1° 每帧都被判成「有改动」，会一直自动下发。
impl PartialEq for Settings {
    fn eq(&self, o: &Self) -> bool {
        self.slots == o.slots
            && self.active_index == o.active_index
            && self.polling_hz == o.polling_hz
            && self.key_scan_hz == o.key_scan_hz
            && self.lod_code == o.lod_code
            && self.motion_sync == o.motion_sync
            && self.linear_correction == o.linear_correction
            && self.ripple_correction == o.ripple_correction
            && angle_deg(self.sensor_angle_x10) == angle_deg(o.sensor_angle_x10)
            && self.glass_mode == o.glass_mode
            && self.debounce_raw == o.debounce_raw
            && self.lift_delay_raw == o.lift_delay_raw
            && self.sleep_minutes == o.sleep_minutes
            && self.rf_strength == o.rf_strength
            && self.rf_protocol == o.rf_protocol
            && self.low_battery_warn == o.low_battery_warn
            && self.performance_blob == o.performance_blob
            && self.active_group == o.active_group
            && self.perf_mode == o.perf_mode
    }
}

/// 0.1° → 固件整度（四舍五入，正负对称）
pub fn angle_deg(x10: i32) -> i32 {
    (x10 as f32 / 10.0).round() as i32
}

impl Settings {
    pub fn from_snap(s: &Snap) -> Settings {
        Settings {
            slots: s.slots(),
            active_index: (s.active_index as usize).min(s.slot_count().saturating_sub(1)),
            polling_hz: polling_to_hz(s.polling_code).max(1000),
            key_scan_hz: SCAN_CODES
                .iter()
                .find(|(c, _)| *c == s.key_scan_rate)
                .map(|(_, hz)| *hz)
                .unwrap_or(1000),
            lod_code: s.lod_code.clamp(1, 11),
            motion_sync: s.motion_sync != 0,
            linear_correction: (s.linear_ripple & 0x01) == 0,
            ripple_correction: (s.linear_ripple & 0x02) == 0,
            sensor_angle_x10: s.sensor_angle as i8 as i32 * 10,
            glass_mode: s.glass_mode != 0,
            debounce_raw: s.debounce_raw,
            lift_delay_raw: s.lift_delay_raw,
            sleep_minutes: s.sleep_minutes,
            rf_strength: if s.rf_strength == 2 { 2 } else { s.rf_strength.min(1) },
            rf_protocol: if s.rf_protocol == 2 { 2 } else { 0 },
            low_battery_warn: s.low_battery_warn != 0,
            performance_blob: s.performance_blob,
            active_group: s.active_group,
            perf_mode: PerfMode::from_code(s.performance_blob[0]),
        }
    }

    pub fn scan_code(&self) -> u8 {
        SCAN_CODES
            .iter()
            .find(|(_, hz)| *hz == self.key_scan_hz)
            .map(|(c, _)| *c)
            .unwrap_or(3)
    }

    fn correction_bits(&self) -> u8 {
        (if self.linear_correction { 0 } else { 1 }) | (if self.ripple_correction { 0 } else { 2 })
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.slots.is_empty() {
            return Err("DPI 档位数不能为 0".into());
        }
        if self.slots.len() > MAX_SLOTS {
            return Err(format!("DPI 档位最多 {} 档", MAX_SLOTS));
        }
        for (i, s) in self.slots.iter().enumerate() {
            if s.x < MIN_DPI || s.x > MAX_DPI || s.y < MIN_DPI || s.y > MAX_DPI {
                return Err(format!(
                    "第 {} 档 DPI 超出 {}-{}（当前 {}/{}）",
                    i + 1,
                    MIN_DPI,
                    MAX_DPI,
                    s.x,
                    s.y
                ));
            }
        }
        if hz_to_polling(self.polling_hz) == 0 {
            return Err("不支持的回报率".into());
        }
        if !(-300..=300).contains(&self.sensor_angle_x10) {
            return Err("传感器角度须在 -30.0°..30.0°".into());
        }
        if self.sleep_minutes != 0xFF && !(2..=120).contains(&self.sleep_minutes) {
            return Err("休眠时间须为 2~120 分钟，或 255 表示永不".into());
        }
        Ok(())
    }

    /// 生成有序写序列（只含与快照不同的项）
    pub fn build_updates(&self, base: &Snap) -> Vec<(u8, Vec<u8>)> {
        let mut out: Vec<(u8, Vec<u8>)> = Vec::new();
        let mut want_x = Vec::new();
        let mut want_y = Vec::new();
        for s in &self.slots {
            want_x.extend_from_slice(&s.x.to_le_bytes());
            want_y.extend_from_slice(&s.y.to_le_bytes());
        }
        if want_x != base.dpi_table_x {
            out.push((0x88, want_x));
        }
        if want_y != base.dpi_table_y {
            out.push((0xC8, want_y));
        }
        let count = (self.slots.len() - 1) as u8;
        if count != base.slot_count_raw {
            out.push((0x96, vec![count]));
        }
        if self.active_index as u8 != base.active_index {
            out.push((0x98, vec![self.active_index as u8]));
        }
        let polling = hz_to_polling(self.polling_hz);
        if polling != base.polling_code {
            out.push((0x80, vec![polling]));
        }
        if self.scan_code() != base.key_scan_rate {
            out.push((0x81, vec![self.scan_code()]));
        }
        if self.lod_code != base.lod_code {
            out.push((0x84, vec![self.lod_code]));
        }
        let sync = if self.motion_sync { 1 } else { 0 };
        if sync != base.motion_sync {
            out.push((0x85, vec![sync]));
        }
        if self.debounce_raw != base.debounce_raw {
            out.push((0xC0, vec![self.debounce_raw]));
        }
        if self.lift_delay_raw != base.lift_delay_raw {
            out.push((0xC1, vec![self.lift_delay_raw]));
        }
        if self.sleep_minutes != base.sleep_minutes {
            out.push((0xC2, vec![self.sleep_minutes]));
        }
        if self.correction_bits() != base.linear_ripple {
            out.push((0xC3, vec![self.correction_bits()]));
        }
        let ang = (self.sensor_angle_x10 as f32 / 10.0).round() as i8 as u8;
        if ang != base.sensor_angle {
            out.push((0xC4, vec![ang]));
        }
        let glass = if self.glass_mode { 1 } else { 0 };
        if glass != base.glass_mode {
            out.push((0xC5, vec![glass]));
        }
        let rf = if self.rf_strength == 2 { 2 } else { if self.rf_strength == 0 { 0 } else { 1 } };
        if rf != base.rf_strength {
            out.push((0xD8, vec![rf]));
        }
        let lowbat = if self.low_battery_warn { 1 } else { 0 };
        if lowbat != base.low_battery_warn {
            out.push((0xD9, vec![lowbat]));
        }
        if self.performance_blob != base.performance_blob {
            out.push((0xDC, self.performance_blob.to_vec()));
        }
        out
    }

    /// 官方规则：选择性能模式时同步调整 0xDC 首字节、0x81 按键扫描率与回报率
    pub fn apply_perf_mode(&mut self, mode: PerfMode) -> Result<(), String> {
        let (lo, hi) = PerfMode::allowed_for_polling(self.polling_hz);
        let code = mode as u8;
        if code < lo || code > hi {
            return Err(format!(
                "{} Hz 下不可选择「{}」（只允许模式 {}..{}），请先调整回报率",
                self.polling_hz,
                mode.name(),
                lo,
                hi
            ));
        }
        self.perf_mode = Some(mode);
        self.performance_blob[0] = code;
        match mode {
            PerfMode::Office => {
                self.polling_hz = self.polling_hz.min(1000);
                self.key_scan_hz = 1000;
            }
            PerfMode::Balanced => {
                self.key_scan_hz = 1000;
            }
            PerfMode::Firepower => {
                self.polling_hz = self.polling_hz.max(500);
                self.key_scan_hz = 2000;
            }
            PerfMode::Supercore => {
                self.polling_hz = self.polling_hz.max(1000);
                self.key_scan_hz = 4000;
            }
            PerfMode::CompeteSupercore | PerfMode::FierceCompete => {
                self.polling_hz = self.polling_hz.max(1000);
                self.key_scan_hz = 8000;
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------- 出厂默认
/// 「鼠标设置」页的「恢复默认」用；不再作为预设方案出现在概览里。
pub fn preset_official() -> Settings {
    Settings {
        slots: vec![
            DpiSlot { x: 400, y: 400 },
            DpiSlot { x: 800, y: 800 },
            DpiSlot { x: 1200, y: 1200 },
            DpiSlot { x: 1600, y: 1600 },
        ],
        active_index: 1,
        polling_hz: 1000,
        key_scan_hz: 1000,
        lod_code: 1,
        motion_sync: true,
        debounce_raw: 8,
        sleep_minutes: 30,
        ..Settings::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn angle_write(s: &Settings) -> Option<Vec<u8>> {
        s.build_updates(&Snap::default())
            .into_iter()
            .find(|(addr, _)| *addr == 0xC4)
            .map(|(_, data)| data)
    }

    #[test]
    fn angle_tenths_round_to_whole_degrees() {
        let mut s = Settings::default();
        s.sensor_angle_x10 = 14;
        assert_eq!(angle_write(&s), Some(vec![1u8]), "1.4° 写入 1°");
        s.sensor_angle_x10 = 11;
        assert_eq!(angle_deg(s.sensor_angle_x10), 1);
        assert_eq!(angle_write(&s), Some(vec![1u8]), "1.1° 写入 1°");
        s.sensor_angle_x10 = 16;
        assert_eq!(angle_write(&s), Some(vec![2u8]));
        s.sensor_angle_x10 = -16;
        assert_eq!(angle_write(&s), Some(vec![(-2i8) as u8]));
        s.sensor_angle_x10 = -300;
        assert_eq!(angle_write(&s), Some(vec![(-30i8) as u8]));
        s.sensor_angle_x10 = 300;
        assert_eq!(angle_write(&s), Some(vec![30u8]));
    }

    #[test]
    fn angle_equality_is_degree_quantised() {
        let mut a = Settings::default();
        a.sensor_angle_x10 = 10;
        let mut b = Settings::default();
        b.sensor_angle_x10 = 11;
        assert_eq!(a, b, "1.0° 与 1.1° 写入同一整度，不该判成有改动");
        b.sensor_angle_x10 = 15;
        assert_ne!(a, b);
        b.sensor_angle_x10 = 16;
        assert_ne!(a, b);
    }
}
