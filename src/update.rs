//! 自动更新：检查 GitHub Release、下载 Setup、静默覆盖安装并重启。
//!
//! 设计取向：
//! - 只走仓库固定的 Releases API，不连第三方更新服务器；
//! - 下载用 Windows 自带 curl.exe，自动带系统代理（注册表 / 环境变量）；
//! - 下载后核对 GitHub 返回的 sha256 digest，再显示安装入口；
//! - 安装用 Inno Setup 静默模式覆盖旧目录，安装完成后由安装器重启新版本。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::app::APP_VERSION;

pub const API_LATEST: &str = "https://api.github.com/repos/nircikt/vt3s-hub/releases/latest";
/// 发布页的「latest」永远 302 到最新 tag：不消耗 API 配额，接口被限流时用它兜底。
pub const REPO_RELEASES_LATEST: &str = "https://github.com/nircikt/vt3s-hub/releases/latest";

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub tag: String,
    pub url: String,
    pub size: u64,
    pub digest: Option<String>,
    pub notes: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Ready,
    Installing,
    Failed,
}

#[derive(Clone, Debug)]
pub struct UpdateState {
    pub phase: Phase,
    pub message: String,
    pub release: Option<Release>,
    pub file: Option<PathBuf>,
    pub received: u64,
    pub total: u64,
    pub last_attempt: Option<Instant>,
    pub dismissed: Option<String>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            phase: Phase::Idle,
            message: String::new(),
            release: None,
            file: None,
            received: 0,
            total: 0,
            last_attempt: None,
            dismissed: None,
        }
    }
}

#[derive(Clone)]
pub struct Updater {
    state: Arc<Mutex<UpdateState>>,
}

impl Updater {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(UpdateState::default())),
        }
    }

    pub fn state(&self) -> UpdateState {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }

    /// 启动后首帧检查一次；之后每 6 小时检查，失败后 30 分钟再试。
    pub fn maybe_auto_check(&self, ctx: &egui::Context) {
        let due = {
            let Ok(st) = self.state.lock() else { return };
            if matches!(
                st.phase,
                Phase::Checking | Phase::Downloading | Phase::Ready | Phase::Installing
            ) {
                return;
            }
            let interval = if st.phase == Phase::Failed {
                Duration::from_secs(30 * 60)
            } else {
                Duration::from_secs(6 * 60 * 60)
            };
            match st.last_attempt {
                None => true,
                Some(t) => t.elapsed() >= interval,
            }
        };
        if due {
            self.check_async(ctx.clone());
        }
    }

    pub fn check_async(&self, ctx: egui::Context) {
        {
            let Ok(mut st) = self.state.lock() else { return };
            if matches!(
                st.phase,
                Phase::Checking | Phase::Downloading | Phase::Installing
            ) {
                return;
            }
            st.phase = Phase::Checking;
            st.message = "正在检查更新…".to_string();
            st.last_attempt = Some(Instant::now());
        }
        let this = self.clone();
        std::thread::spawn(move || {
            let result = check_now();
            if let Ok(mut st) = this.state.lock() {
                match result {
                    Ok(release) => {
                        let current = current_version();
                        st.release = Some(release.clone());
                        if is_newer(&release.version, &current) {
                            st.phase = Phase::Available;
                            st.message = format!("发现新版本 v{}", release.version);
                        } else {
                            st.phase = Phase::UpToDate;
                            st.message = format!("已是最新版本 v{}", current);
                        }
                    }
                    Err(err) => {
                        st.phase = Phase::Failed;
                        st.release = None;
                        st.message = err;
                    }
                }
            }
            ctx.request_repaint();
        });
    }

    /// auto_install=true：下载完成后直接静默覆盖安装并重启（一键更新）。
    pub fn download_async(&self, ctx: egui::Context, auto_install: bool) {
        let (release, path) = {
            let Ok(mut st) = self.state.lock() else { return };
            if matches!(st.phase, Phase::Downloading | Phase::Installing) {
                return;
            }
            let Some(release) = st.release.clone() else { return };
            let path = update_file_path(&release);
            st.phase = Phase::Downloading;
            st.message = format!("正在下载 v{}…", release.version);
            st.received = 0;
            st.total = release.size;
            st.file = Some(path.clone());
            (release, path)
        };
        let this = self.clone();
        std::thread::spawn(move || {
            let result = download_blocking(&release, &path, |got, total| {
                if let Ok(mut st) = this.state.lock() {
                    st.received = got;
                    st.total = total;
                }
            });
            match result {
                Ok(()) => {
                    if auto_install {
                        if let Ok(mut st) = this.state.lock() {
                            st.phase = Phase::Installing;
                            st.message = format!("正在安装 v{}…", release.version);
                        }
                        match this.install() {
                            Ok(()) => std::process::exit(0),
                            Err(err) => {
                                if let Ok(mut st) = this.state.lock() {
                                    st.phase = Phase::Failed;
                                    st.message = err;
                                }
                            }
                        }
                    } else if let Ok(mut st) = this.state.lock() {
                        st.phase = Phase::Ready;
                        st.message = format!("v{} 已下载完成，可以安装", release.version);
                    }
                }
                Err(err) => {
                    if let Ok(mut st) = this.state.lock() {
                        st.phase = Phase::Failed;
                        st.message = err;
                    }
                }
            }
            ctx.request_repaint();
        });
    }

    /// 调用安装器并退出当前进程。安装器会在静默安装结束后重启新版本。
    pub fn install(&self) -> Result<(), String> {
        let path = {
            let Ok(st) = self.state.lock() else {
                return Err("更新状态不可用".to_string());
            };
            st.file
                .clone()
                .ok_or_else(|| "没有已下载的安装包".to_string())?
        };
        if !path.is_file() {
            return Err(format!("安装包消失：{}", path.display()));
        }
        spawn_installer(&path)
    }

    pub fn dismiss(&self, version: &str) {
        if let Ok(mut st) = self.state.lock() {
            st.dismissed = Some(version.to_string());
        }
    }
}

/// 供 CLI 验收使用：阻塞下载安装包。
pub fn download_to(release: &Release, path: &Path) -> Result<(), String> {
    download_blocking(release, path, |_, _| {})
}

/// 启动静默安装器；安装完成后由 Inno Setup 重启新版本。
pub fn spawn_installer(path: &Path) -> Result<(), String> {
        let helper = update_dir().join("apply-update.cmd");
        let body = format!(
            "@echo off\r\n\
             chcp 65001 >nul\r\n\
             ping -n 3 127.0.0.1 >nul\r\n\
             taskkill /IM vt3s-hub.exe /F >nul 2>&1\r\n\
             start \"\" /wait \"{}\" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /CLOSEAPPLICATIONS\r\n\
             del /f /q \"{}\" >nul 2>&1\r\n",
            path.display(),
            path.display()
        );
        std::fs::write(&helper, body)
            .map_err(|e| format!("写入更新脚本失败：{e}"))?;
        let mut cmd = Command::new("cmd.exe");
        // 让 std 负责给含空格的路径加引号；自己再包一层引号会被 cmd 当成字面量。
        cmd.arg("/C").arg(&helper);
        no_window(&mut cmd);
        cmd.spawn()
            .map_err(|e| format!("启动安装器失败：{e}"))?;
        Ok(())
}

pub fn current_version() -> String {
    // 仅供自动化验收模拟旧版本；正常启动永远使用编译版本号。
    if let Ok(v) = std::env::var("VT3S_HUB_VERSION_OVERRIDE") {
        let v = v.trim();
        if !v.is_empty() {
            return v.to_string();
        }
    }
    APP_VERSION.to_string()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let a = version_parts(latest);
    let b = version_parts(current);
    for i in 0..a.len().max(b.len()) {
        let x = *a.get(i).unwrap_or(&0);
        let y = *b.get(i).unwrap_or(&0);
        if x != y {
            return x > y;
        }
    }
    false
}

fn version_parts(v: &str) -> Vec<u64> {
    v.trim_start_matches(['v', 'V'])
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u64>().unwrap_or(0))
        .collect()
}

pub fn check_now() -> Result<Release, String> {
    let api_err = match http_get(API_LATEST).and_then(|body| parse_release(&body)) {
        Ok(release) => return Ok(release),
        Err(err) => err,
    };
    // 403 限流 / 接口被墙时改走发布页跳转，仍然能判断「是不是最新版本」
    match latest_via_redirect() {
        Ok(release) => Ok(release),
        Err(retry_err) => Err(format!("{api_err}；{retry_err}")),
    }
}

/// 只读发布页的 302 目标，解析出最新 tag 与安装包地址。
fn latest_via_redirect() -> Result<Release, String> {
    let mut cmd = Command::new(curl_path());
    cmd.args([
        "-sS",
        "-L",
        "--connect-timeout",
        "15",
        "--max-time",
        "20",
        "-o",
        "NUL",
        "-w",
        "%{url_effective}",
    ]);
    if let Some(proxy) = proxy_spec() {
        cmd.arg("--proxy").arg(proxy);
    }
    cmd.arg(REPO_RELEASES_LATEST);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    no_window(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("发布页兜底失败：{e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("发布页兜底失败：{}", err.trim()));
    }
    let url = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let tag = url
        .rsplit_once("/tag/")
        .map(|(_, t)| t.trim_end_matches('/').to_string())
        .filter(|t| !t.is_empty())
        .ok_or_else(|| format!("发布页没有跳到 tag：{}", url))?;
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    if version.is_empty() || !version.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("发布页 tag 异常：{tag}"));
    }
    let asset = format!("VT3S-HUB-{version}-Setup.exe");
    Ok(Release {
        version: version.clone(),
        tag,
        url: format!(
            "https://github.com/nircikt/vt3s-hub/releases/download/v{version}/{asset}"
        ),
        size: 0,
        digest: None,
        notes: String::new(),
    })
}

pub(crate) fn parse_release(body: &str) -> Result<Release, String> {
    let value: serde_json::Value =
        serde_json::from_str(body).map_err(|e| format!("解析 GitHub 响应失败：{e}"))?;
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "GitHub 响应缺少 tag_name".to_string())?;
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    let notes = value
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let assets = value
        .get("assets")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "GitHub 响应缺少 assets".to_string())?;
    let asset = assets
        .iter()
        .find(|a| {
            a.get("name")
                .and_then(|v| v.as_str())
                .map(|n| n.starts_with("VT3S-HUB-") && n.ends_with("-Setup.exe"))
                .unwrap_or(false)
        })
        .ok_or_else(|| "该版本没有 Setup 安装包".to_string())?;
    let url = asset
        .get("browser_download_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "安装包缺少下载地址".to_string())?
        .to_string();
    let size = asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
    let digest = asset
        .get("digest")
        .and_then(|v| v.as_str())
        .map(|d| d.trim_start_matches("sha256:").to_ascii_lowercase());
    Ok(Release {
        version,
        tag: tag.to_string(),
        url,
        size,
        digest,
        notes,
    })
}

fn http_get(url: &str) -> Result<String, String> {
    let mut cmd = Command::new(curl_path());
    cmd.args([
        "-sSL",
        "--connect-timeout",
        "15",
        "--max-time",
        "30",
        "-A",
        "VT3S-HUB-Updater",
        "-H",
        "Accept: application/vnd.github+json",
        "-w",
        "\n%{http_code}",
    ]);
    if let Some(proxy) = proxy_spec() {
        cmd.arg("--proxy").arg(proxy);
    }
    cmd.arg(url);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    no_window(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("调用 curl 失败：{e}"))?;
    let raw = String::from_utf8_lossy(&out.stdout).to_string();
    let (body, code) = match raw.rsplit_once('\n') {
        Some((body, code)) => (body.to_string(), code.trim().parse::<u16>().unwrap_or(0)),
        None => (raw.clone(), 0),
    };
    if code == 200 {
        return Ok(body);
    }
    if code == 0 {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "检查更新失败：连不上 GitHub（{}）",
            if err.trim().is_empty() {
                "网络不可达"
            } else {
                err.trim()
            }
        ));
    }
    if code == 403 || code == 429 {
        return Err(format!(
            "检查更新失败：GitHub 接口限流（HTTP {code}），改用发布页核对"
        ));
    }
    Err(format!("检查更新失败：GitHub 返回 HTTP {code}"))
}

fn download_blocking(
    release: &Release,
    path: &Path,
    mut progress: impl FnMut(u64, u64),
) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("创建更新目录失败：{e}"))?;
    }
    let _ = std::fs::remove_file(path);
    let mut cmd = Command::new(curl_path());
    cmd.args([
        "-fL",
        "--retry",
        "3",
        "--retry-delay",
        "1",
        "--connect-timeout",
        "15",
        "--max-time",
        "900",
        "-A",
        "VT3S-HUB-Updater",
        "-o",
    ]);
    cmd.arg(path);
    if let Some(proxy) = proxy_spec() {
        cmd.arg("--proxy").arg(proxy);
    }
    cmd.arg(&release.url);
    cmd.stdout(Stdio::null()).stderr(Stdio::piped());
    no_window(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("启动下载失败：{e}"))?;
    loop {
        let got = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        progress(got, release.size.max(got));
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let mut err = String::new();
                    if let Some(mut e) = child.stderr.take() {
                        use std::io::Read;
                        let _ = e.read_to_string(&mut err);
                    }
                    return Err(format!("下载失败：{}", err.trim()));
                }
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(120)),
            Err(e) => return Err(format!("等待下载失败：{e}")),
        }
    }
    let size = std::fs::metadata(path)
        .map_err(|e| format!("读取下载文件失败：{e}"))?
        .len();
    if release.size > 0 && size != release.size {
        return Err(format!(
            "下载大小不一致：期望 {} 字节，实际 {} 字节",
            release.size, size
        ));
    }
    let head = std::fs::read(path)
        .map_err(|e| format!("读取安装包失败：{e}"))?;
    if head.len() < 2 || &head[..2] != b"MZ" {
        return Err("下载结果不是 Windows 安装包".to_string());
    }
    if let Some(want) = &release.digest {
        let got = sha256_file(path)?;
        if !got.eq_ignore_ascii_case(want) {
            let _ = std::fs::remove_file(path);
            return Err(format!("安装包校验失败：期望 {want}，实际 {got}"));
        }
    }
    progress(size, size.max(release.size));
    Ok(())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut cmd = Command::new(certutil_path());
    cmd.args(["-hashfile"]).arg(path).arg("SHA256");
    cmd.stdout(Stdio::piped()).stderr(Stdio::null());
    no_window(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("调用 certutil 失败：{e}"))?;
    if !out.status.success() {
        return Err("certutil 计算 SHA256 失败".to_string());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let h: String = line.chars().filter(|c| c.is_ascii_hexdigit()).collect();
        if h.len() == 64 {
            return Ok(h.to_ascii_lowercase());
        }
    }
    Err("没有从 certutil 输出里读到 SHA256".to_string())
}

fn update_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("VT3S HUB")
        .join("updates")
}

fn update_file_path(release: &Release) -> PathBuf {
    let name = release
        .url
        .rsplit('/')
        .next()
        .filter(|n| n.ends_with(".exe"))
        .unwrap_or("VT3S-HUB-Setup.exe");
    update_dir().join(name)
}

pub(crate) fn curl_path() -> PathBuf {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let p = PathBuf::from(windir).join("System32").join("curl.exe");
    if p.is_file() {
        p
    } else {
        PathBuf::from("curl.exe")
    }
}

fn certutil_path() -> PathBuf {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let p = PathBuf::from(windir).join("System32").join("certutil.exe");
    if p.is_file() {
        p
    } else {
        PathBuf::from("certutil.exe")
    }
}

pub(crate) fn proxy_spec() -> Option<String> {
    for key in ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
        if let Ok(v) = std::env::var(key) {
            if let Some(p) = normalize_proxy(&v) {
                return Some(p);
            }
        }
    }
    use winreg::enums::HKEY_CURRENT_USER;
    let key = winreg::RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings")
        .ok()?;
    let enabled: u32 = key.get_value("ProxyEnable").unwrap_or(0);
    if enabled == 0 {
        return None;
    }
    let server: String = key.get_value("ProxyServer").ok()?;
    pick_proxy_server(&server)
}

fn normalize_proxy(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if raw.contains('=') {
        pick_proxy_server(raw)
    } else if raw.contains("://") {
        Some(raw.to_string())
    } else {
        Some(format!("http://{raw}"))
    }
}

fn pick_proxy_server(raw: &str) -> Option<String> {
    if raw.contains('=') {
        for part in raw.split(';') {
            let mut it = part.splitn(2, '=');
            let scheme = it.next().unwrap_or("").trim();
            let server = it.next().unwrap_or("").trim();
            if !server.is_empty()
                && (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
            {
                return Some(if server.contains("://") {
                    server.to_string()
                } else {
                    format!("http://{server}")
                });
            }
        }
        None
    } else {
        let s = raw.trim();
        if s.is_empty() {
            None
        } else {
            Some(format!("http://{s}"))
        }
    }
}

pub(crate) fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(is_newer("1.0.7", "1.0.6"));
        assert!(is_newer("1.0.10", "1.0.9"));
        assert!(!is_newer("1.0.6", "1.0.6"));
        assert!(!is_newer("1.0.5", "1.0.6"));
    }

    #[test]
    fn parse_release_json() {
        let body = r#"{
          "tag_name": "v1.0.7",
          "body": "test notes",
          "assets": [
            {"name":"vt3s-hub.exe","browser_download_url":"https://example/vt3s-hub.exe","size":10},
            {"name":"VT3S-HUB-1.0.7-Setup.exe","browser_download_url":"https://example/VT3S-HUB-1.0.7-Setup.exe","size":123,"digest":"sha256:ABCDEF"}
          ]
        }"#;
        let r = parse_release(body).unwrap();
        assert_eq!(r.version, "1.0.7");
        assert_eq!(r.size, 123);
        assert_eq!(r.digest.as_deref(), Some("abcdef"));
    }
}
