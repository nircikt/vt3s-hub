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
#[derive(Clone, PartialEq)]
pub struct Settings {
    pub slots: Vec<DpiSlot>,
    pub active_index: usize,
    pub polling_hz: u16,
    pub key_scan_hz: u16,
    pub lod_code: u8,
    pub motion_sync: bool,
    pub linear_correction: bool,
    pub ripple_correction: bool,
    pub sensor_angle: i32,
    pub glass_mode: bool,
    pub debounce_raw: u8,
    pub lift_delay_raw: u8,
    pub sleep_minutes: u8,
    pub rf_strength: u8,
    pub rf_protocol: u8,
    pub low_battery_warn: bool,
    pub performance_blob: [u8; 7],
    pub active_group: i32,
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
            sensor_angle: 0,
            glass_mode: false,
            debounce_raw: 4,
            lift_delay_raw: 2,
            sleep_minutes: 0xFF,
            rf_strength: 1,
            rf_protocol: 0,
            low_battery_warn: true,
            performance_blob: [0, 0, 1, 4, 4, 4, 3],
            active_group: 1,
        }
    }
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
            sensor_angle: s.sensor_angle as i8 as i32,
            glass_mode: s.glass_mode != 0,
            debounce_raw: s.debounce_raw,
            lift_delay_raw: s.lift_delay_raw,
            sleep_minutes: s.sleep_minutes,
            rf_strength: if s.rf_strength == 2 { 2 } else { s.rf_strength.min(1) },
            rf_protocol: if s.rf_protocol == 2 { 2 } else { 0 },
            low_battery_warn: s.low_battery_warn != 0,
            performance_blob: s.performance_blob,
            active_group: s.active_group,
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
        if !(-128..=127).contains(&self.sensor_angle) {
            return Err("传感器角度须在 -128..127".into());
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
        let ang = self.sensor_angle as i8 as u8;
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
}

// ---------------------------------------------------------------- 预设
pub struct Preset {
    pub name: &'static str,
    pub note: &'static str,
    pub settings: fn() -> Settings,
}

pub fn preset_precision() -> Settings {
    Settings {
        slots: vec![DpiSlot { x: 800, y: 800 }],
        active_index: 0,
        polling_hz: 2000,
        key_scan_hz: 4000,
        lod_code: 1,
        motion_sync: false,
        linear_correction: false,
        ripple_correction: false,
        sensor_angle: 0,
        glass_mode: false,
        debounce_raw: 2,
        lift_delay_raw: 2,
        sleep_minutes: 0xFF,
        rf_strength: 1,
        rf_protocol: 0,
        low_battery_warn: true,
        performance_blob: [0, 0, 1, 4, 4, 4, 3],
        active_group: 1,
    }
}

pub fn preset_balanced() -> Settings {
    Settings {
        slots: vec![
            DpiSlot { x: 800, y: 800 },
            DpiSlot { x: 1600, y: 1600 },
            DpiSlot { x: 3200, y: 3200 },
        ],
        active_index: 1,
        polling_hz: 1000,
        key_scan_hz: 2000,
        lod_code: 2,
        motion_sync: false,
        linear_correction: false,
        ripple_correction: false,
        debounce_raw: 4,
        ..Settings::default()
    }
}

pub fn preset_fast() -> Settings {
    Settings {
        slots: vec![
            DpiSlot { x: 800, y: 800 },
            DpiSlot { x: 1600, y: 1600 },
            DpiSlot { x: 3200, y: 3200 },
            DpiSlot { x: 6400, y: 6400 },
        ],
        active_index: 1,
        polling_hz: 1000,
        key_scan_hz: 1000,
        lod_code: 3,
        motion_sync: true,
        debounce_raw: 6,
        ..Settings::default()
    }
}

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

pub const PRESETS: [Preset; 4] = [
    Preset {
        name: "精度优先",
        note: "单档 800 DPI · 2000Hz",
        settings: preset_precision,
    },
    Preset {
        name: "均衡",
        note: "800 / 1600 / 3200 · 1000Hz",
        settings: preset_balanced,
    },
    Preset {
        name: "快速甩枪",
        note: "6400 上限 · 移动同步开",
        settings: preset_fast,
    },
    Preset {
        name: "官方默认",
        note: "4 档 · 30 分钟休眠",
        settings: preset_official,
    },
];
