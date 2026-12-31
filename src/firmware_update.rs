//! 官方驱动 / 固件更新通道：解析雷柏下载中心 VT3S 页面的官方驱动版本、日期与下载链接。
//! 只读取官方公开页面，不自动刷写固件；刷写仍由官方 A HUB 完成。

use crate::update::{curl_path, no_window, proxy_spec};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const OFFICIAL_VT3S_PAGE: &str = "https://www.rapoo.cn/downloadcenter?model=VT3S";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfficialFirmware {
    pub version: String,
    pub date: String,
    pub url: String,
    pub file_name: String,
}

#[derive(Clone, Debug, Default)]
pub struct FirmwareState {
    pub checking: bool,
    pub latest: Option<OfficialFirmware>,
    pub message: String,
    pub last_check: Option<Instant>,
}

#[derive(Clone, Default)]
pub struct FirmwareChecker {
    state: Arc<Mutex<FirmwareState>>,
}

impl FirmwareChecker {
    pub fn state(&self) -> FirmwareState {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn maybe_auto_check(&self, ctx: &eframe::egui::Context) {
        let due = {
            let Ok(st) = self.state.lock() else { return };
            if st.checking {
                return;
            }
            st.last_check.map(|t| t.elapsed() >= Duration::from_secs(6 * 60 * 60)).unwrap_or(true)
        };
        if due {
            self.check_async(ctx.clone());
        }
    }

    pub fn check_async(&self, ctx: eframe::egui::Context) {
        {
            let Ok(mut st) = self.state.lock() else { return };
            if st.checking {
                return;
            }
            st.checking = true;
            st.message = "正在查询官方驱动 / 固件更新…".to_string();
            st.last_check = Some(Instant::now());
        }
        let state = self.state.clone();
        std::thread::spawn(move || {
            let result = fetch_official();
            if let Ok(mut st) = state.lock() {
                st.checking = false;
                match result {
                    Ok(info) => {
                        st.message = format!("官方发布 {}（{}）", info.version, info.date);
                        st.latest = Some(info);
                    }
                    Err(e) => {
                        st.message = e;
                    }
                }
            }
            ctx.request_repaint();
        });
    }
}

/// 解析页面里「Windows系统-V系列游戏鼠标游戏键盘驱动…-游戏电竞类-V1.6.29版-20251011更新」
/// 与其紧随的官方下载链接。
pub fn parse_official_page(body: &str) -> Option<OfficialFirmware> {
    let mut best: Option<OfficialFirmware> = None;
    let mut search = 0usize;
    while let Some(pos) = body[search..].find("VT3S/VT960PRO") {
        let start = search + pos;
        let end = (start + 1600).min(body.len());
        let chunk = &body[start..end];
        let ver = chunk.find("-V").and_then(|i| {
            let tail = &chunk[i + 2..];
            let digits: String = tail
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let rest = &tail[digits.len()..];
            if !digits.is_empty() && digits.contains('.') && rest.starts_with("版") {
                Some(digits)
            } else {
                None
            }
        });
        let date = chunk.find("更新").and_then(|i| {
            let prev = &chunk[..i];
            let digits: String = prev
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            (digits.len() == 8).then_some(digits)
        });
        let url = chunk.find("https://web.rapoo.cn/official-site/").and_then(|i| {
            let tail = &chunk[i..];
            let len = tail
                .find('"')
                .or_else(|| tail.find('<'))
                .unwrap_or(tail.len());
            let u = &tail[..len];
            u.ends_with(".exe").then(|| u.to_string())
        });
        if let (Some(version), Some(date), Some(url)) = (ver, date, url) {
            let file_name = url.rsplit('/').next().unwrap_or("").to_string();
            let cand = OfficialFirmware { version, date, url, file_name };
            let newer = best.as_ref().map(|b| version_gt(&cand.version, &b.version)).unwrap_or(true);
            if newer {
                best = Some(cand);
            }
        }
        search = start + 4;
    }
    best
}

fn version_gt(a: &str, b: &str) -> bool {
    let pa: Vec<u64> = a.split('.').filter_map(|s| s.parse().ok()).collect();
    let pb: Vec<u64> = b.split('.').filter_map(|s| s.parse().ok()).collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = *pa.get(i).unwrap_or(&0);
        let y = *pb.get(i).unwrap_or(&0);
        if x != y {
            return x > y;
        }
    }
    false
}

pub fn fetch_official() -> Result<OfficialFirmware, String> {
    let mut cmd = Command::new(curl_path());
    cmd.args(["-sSL", "--connect-timeout", "15", "--max-time", "30", "-A", "VT3S-HUB-Updater"]);
    if let Some(proxy) = proxy_spec() {
        cmd.arg("--proxy").arg(proxy);
    }
    cmd.arg(OFFICIAL_VT3S_PAGE);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    no_window(&mut cmd);
    let out = cmd.output().map_err(|e| format!("调用 curl 失败：{e}"))?;
    if !out.status.success() {
        return Err(format!("官方页面请求失败：{}", String::from_utf8_lossy(&out.stderr).trim().to_string()));
    }
    let body = String::from_utf8_lossy(&out.stdout);
    parse_official_page(&body).ok_or_else(|| "官方页面未解析到 VT3S 驱动版本".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_official_feed() {
        let html = r#"Windows系统-V系列游戏鼠标游戏键盘驱动-VT3PRO MAX双高速双模版/VT3PRO双高速双模版/VT1PRO MAX双高速双模版/VT1PRO双高速双模版/VT9PRO双高速双模版/VT9PRO/VT9/VT3S/VT960PRO/VT960S/VT950PRO/VT950S/VT350S/V300PRO/V300W/V30W/V200W/V20W/V700-8A/V700DIY/V700RGB合金版/V500PRO多模版(双形态)/V500PRO双模版(双形态)/VT900S/VT30(2022版)/V28S(2022版)/V25S(2022版)/V22S(2022版)/V20S(2022版)-游戏电竞类-V1.6.29版-20251011更新</p><div><a href="https://web.rapoo.cn/official-site/Rapoo_Game_Dev_Driver_Setup_1_6_29_20251011_2b7d0e4454.exe""#;
        let r = parse_official_page(html).unwrap();
        assert_eq!(r.version, "1.6.29");
        assert_eq!(r.date, "20251011");
        assert!(r.url.contains("1_6_29_20251011"));
    }
}
