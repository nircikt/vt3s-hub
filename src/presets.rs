//! 用户自定义预设方案 —— 存 `%APPDATA%\VT3S HUB\presets.json`。
//!
//! 出厂那 4 个写死的方案（精度优先 / 均衡 / 快速甩枪 / 官方默认）已经删掉，
//! 改成用户自己「把当前这组参数存成方案」，可以改名、可以删，最多 [`MAX_PRESETS`] 个。

use crate::model::{
    hz_to_polling, DpiSlot, PerfMode, Settings, MAX_DPI, MAX_SLOTS, MIN_DPI, SCAN_CODES,
};
use serde_json::{json, Value};
use std::path::PathBuf;

pub const MAX_PRESETS: usize = 4;
pub const MAX_NAME: usize = 16;

#[derive(Clone, Debug)]
pub struct UserPreset {
    pub name: String,
    pub settings: Settings,
}

pub fn dir() -> PathBuf {
    match std::env::var_os("APPDATA") {
        Some(v) => PathBuf::from(v).join("VT3S HUB"),
        None => std::env::temp_dir().join("VT3S HUB"),
    }
}

pub fn path() -> PathBuf {
    dir().join("presets.json")
}

/// 名字去掉首尾空白、限长；空的返回 None。
pub fn clean_name(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    Some(t.chars().take(MAX_NAME).collect())
}

pub fn load() -> Vec<UserPreset> {
    let text = match std::fs::read_to_string(path()) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let root: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr = root
        .get("presets")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for item in arr.into_iter().take(MAX_PRESETS) {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let Some(name) = clean_name(name) else { continue };
        let s = item.get("settings").cloned().unwrap_or(Value::Null);
        out.push(UserPreset {
            name,
            settings: settings_from_json(&s),
        });
    }
    out
}

pub fn save(list: &[UserPreset]) {
    let arr: Vec<Value> = list
        .iter()
        .take(MAX_PRESETS)
        .map(|p| {
            json!({
                "name": p.name,
                "settings": settings_to_json(&p.settings),
            })
        })
        .collect();
    let body = json!({ "version": 1, "presets": arr });
    let Ok(text) = serde_json::to_string_pretty(&body) else {
        return;
    };
    let _ = std::fs::create_dir_all(dir());
    let target = path();
    let tmp = target.with_extension("json.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &target);
    }
}

pub fn settings_to_json(s: &Settings) -> Value {
    let slots: Vec<Value> = s
        .slots
        .iter()
        .map(|d| json!({ "x": d.x, "y": d.y }))
        .collect();
    json!({
        "slots": slots,
        "active_index": s.active_index,
        "polling_hz": s.polling_hz,
        "key_scan_hz": s.key_scan_hz,
        "lod_code": s.lod_code,
        "motion_sync": s.motion_sync,
        "linear_correction": s.linear_correction,
        "ripple_correction": s.ripple_correction,
        "sensor_angle_x10": s.sensor_angle_x10,
        "glass_mode": s.glass_mode,
        "debounce_raw": s.debounce_raw,
        "lift_delay_raw": s.lift_delay_raw,
        "sleep_minutes": s.sleep_minutes,
        "rf_strength": s.rf_strength,
        "rf_protocol": s.rf_protocol,
        "low_battery_warn": s.low_battery_warn,
        "performance_blob": s.performance_blob,
        "active_group": s.active_group,
        "perf_mode": s.perf_mode.map(|m| m as u8),
    })
}

pub fn settings_from_json(v: &Value) -> Settings {
    let mut out = Settings::default();

    if let Some(arr) = v.get("slots").and_then(|x| x.as_array()) {
        let mut slots = Vec::new();
        for item in arr.iter().take(MAX_SLOTS) {
            let x = item.get("x").and_then(|n| n.as_u64()).unwrap_or(800) as u16;
            let y = item.get("y").and_then(|n| n.as_u64()).unwrap_or(x as u64) as u16;
            slots.push(DpiSlot {
                x: x.clamp(MIN_DPI, MAX_DPI),
                y: y.clamp(MIN_DPI, MAX_DPI),
            });
        }
        if !slots.is_empty() {
            out.slots = slots;
        }
    }
    out.active_index = (num_i64(v, "active_index", 0).max(0) as usize)
        .min(out.slots.len().saturating_sub(1));

    let polling = num_i64(v, "polling_hz", 1000).clamp(0, 65535) as u16;
    out.polling_hz = if hz_to_polling(polling) != 0 { polling } else { 1000 };

    let scan = num_i64(v, "key_scan_hz", 1000).clamp(0, 65535) as u16;
    out.key_scan_hz = if SCAN_CODES.iter().any(|(_, hz)| *hz == scan) {
        scan
    } else {
        1000
    };

    out.lod_code = num_i64(v, "lod_code", 1).clamp(1, 11) as u8;
    out.motion_sync = flag(v, "motion_sync", false);
    out.linear_correction = flag(v, "linear_correction", false);
    out.ripple_correction = flag(v, "ripple_correction", false);
    out.sensor_angle_x10 = num_i64(v, "sensor_angle_x10", 0).clamp(-300, 300) as i32;
    out.glass_mode = flag(v, "glass_mode", false);
    out.debounce_raw = num_i64(v, "debounce_raw", 4).clamp(0, 20) as u8;
    out.lift_delay_raw = num_i64(v, "lift_delay_raw", 2).clamp(0, 20) as u8;

    let sleep = num_i64(v, "sleep_minutes", 255).clamp(0, 255) as u8;
    out.sleep_minutes = if sleep == 0xFF || (2..=120).contains(&sleep) {
        sleep
    } else {
        0xFF
    };

    out.rf_strength = match num_i64(v, "rf_strength", 1) {
        2 => 2,
        n if n >= 1 => 1,
        _ => 0,
    };
    out.rf_protocol = if num_i64(v, "rf_protocol", 0) == 2 { 2 } else { 0 };
    out.low_battery_warn = flag(v, "low_battery_warn", true);

    if let Some(arr) = v.get("performance_blob").and_then(|x| x.as_array()) {
        let mut blob = out.performance_blob;
        for (i, item) in arr.iter().take(7).enumerate() {
            blob[i] = item.as_u64().unwrap_or(blob[i] as u64).min(255) as u8;
        }
        out.performance_blob = blob;
    }
    out.active_group = num_i64(v, "active_group", 1).clamp(0, 7) as i32;
    out.perf_mode = v
        .get("perf_mode")
        .and_then(|x| x.as_u64())
        .and_then(|n| PerfMode::from_code(n.min(255) as u8))
        .or_else(|| PerfMode::from_code(out.performance_blob[0]));
    out
}

fn num_i64(v: &Value, key: &str, default: i64) -> i64 {
    v.get(key).and_then(|x| x.as_i64()).unwrap_or(default)
}

fn flag(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(|x| x.as_bool()).unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_name_trims_and_limits() {
        assert_eq!(clean_name("  三角洲  ").as_deref(), Some("三角洲"));
        assert_eq!(clean_name("   "), None);
        let long: String = "一二三四五六七八九十一二三四五六七八".chars().take(30).collect();
        assert_eq!(clean_name(&long).unwrap().chars().count(), MAX_NAME);
    }

    #[test]
    fn settings_roundtrip_keeps_values() {
        let mut s = Settings::default();
        s.slots = vec![
            DpiSlot { x: 400, y: 800 },
            DpiSlot { x: 1600, y: 1600 },
            DpiSlot { x: 3200, y: 3200 },
        ];
        s.active_index = 2;
        s.polling_hz = 2000;
        s.key_scan_hz = 4000;
        s.lod_code = 3;
        s.motion_sync = true;
        s.sensor_angle_x10 = -11;
        s.sleep_minutes = 30;
        s.rf_protocol = 2;
        s.performance_blob = [3, 1, 2, 4, 4, 4, 3];
        s.perf_mode = Some(PerfMode::Supercore);

        let back = settings_from_json(&settings_to_json(&s));
        assert_eq!(back.slots, s.slots);
        assert_eq!(back.active_index, 2);
        assert_eq!(back.polling_hz, 2000);
        assert_eq!(back.key_scan_hz, 4000);
        assert_eq!(back.lod_code, 3);
        assert!(back.motion_sync);
        assert_eq!(back.sensor_angle_x10, -11);
        assert_eq!(back.sleep_minutes, 30);
        assert_eq!(back.rf_protocol, 2);
        assert_eq!(back.performance_blob, [3, 1, 2, 4, 4, 4, 3]);
        assert_eq!(back.perf_mode, Some(PerfMode::Supercore));
    }

    #[test]
    fn broken_json_falls_back_to_defaults() {
        let s = settings_from_json(&json!({ "polling_hz": 777, "key_scan_hz": 1 }));
        assert_eq!(s.polling_hz, 1000);
        assert_eq!(s.key_scan_hz, 1000);
        assert_eq!(s.slots.len(), 1);
    }

    #[test]
    fn save_and_load_through_disk() {
        let base = std::env::temp_dir().join(format!("vt3s-presets-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::env::set_var("APPDATA", &base);

        let mut fast = Settings::default();
        fast.polling_hz = 2000;
        fast.key_scan_hz = 4000;
        let list = vec![
            UserPreset {
                name: "三角洲".into(),
                settings: fast,
            },
            UserPreset {
                name: "办公".into(),
                settings: Settings::default(),
            },
        ];
        save(&list);
        assert!(path().exists(), "presets.json 应写进 APPDATA\\VT3S HUB");

        let back = load();
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].name, "三角洲");
        assert_eq!(back[0].settings.polling_hz, 2000);
        assert_eq!(back[0].settings.key_scan_hz, 4000);
        assert_eq!(back[1].name, "办公");

        let _ = std::fs::remove_dir_all(&base);
    }
}
