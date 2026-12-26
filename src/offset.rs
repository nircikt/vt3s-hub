#![allow(dead_code)]
// 虚拟偏移内核：对外暴露的完整 API 暂未全部接线
//! 传感器虚拟偏移补偿内核（Rust 版，迁移自 VT3S Tuner 的 virtual_offset_core.h v3）
//!
//! 刚体平面运动：
//!     v_sensor = v_pivot + ω × R(φ)·r0
//!     v_pivot  = v_sensor − ω × R(φ)·r0
//! r0 是设备坐标系里的固定矢量，设备转过 φ 后它跟着转，所以补偿必须用 R(φ)·r0；
//! φ 由 ω 积分得到（带 0.2%/帧 慢速泄漏防漂移）。ω 用滑动窗口角度差分估计 ——
//! 1000Hz 下单帧位移常只有 1~7 counts，单帧差分会被 ±0.5count 量化噪声淹没。
//!
//! 本模块只做「主机侧评估预览」：不写板载、不改系统光标、不注入游戏进程。

use std::f64::consts::PI;

#[derive(Clone, Debug)]
pub struct Config {
    pub dpi: f64,
    pub r_mm: f64,
    pub r_dir_deg: f64,
    pub win: i32,
    pub gate_counts: f64,
    pub phi_leak: f64,
    pub phi_max_deg: f64,
    pub enable: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            dpi: 1600.0,
            r_mm: 12.0,
            r_dir_deg: 90.0,
            win: 8,
            gate_counts: 1.0,
            phi_leak: 0.002,
            phi_max_deg: 120.0,
            enable: true,
        }
    }
}

pub struct Filter {
    cfg: Config,
    bx: [f64; 64],
    by: [f64; 64],
    head: usize,
    n: usize,
    omega: f64,
    phi: f64,
    last_out: f64,
}

impl Filter {
    pub fn new(cfg: Config) -> Filter {
        let mut f = Filter {
            cfg: cfg.clone(),
            bx: [0.0; 64],
            by: [0.0; 64],
            head: 0,
            n: 0,
            omega: 0.0,
            phi: 0.0,
            last_out: 0.0,
        };
        f.configure(cfg);
        f
    }

    pub fn configure(&mut self, mut cfg: Config) {
        cfg.win = cfg.win.clamp(2, 32);
        self.cfg = cfg;
        self.reset();
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    pub fn set_enabled(&mut self, on: bool) {
        self.cfg.enable = on;
    }

    pub fn reset(&mut self) {
        self.n = 0;
        self.head = 0;
        self.phi = 0.0;
        self.omega = 0.0;
        self.last_out = 0.0;
        self.bx = [0.0; 64];
        self.by = [0.0; 64];
    }

    pub fn omega(&self) -> f64 {
        self.omega
    }
    pub fn phi(&self) -> f64 {
        self.phi
    }
    pub fn last_out(&self) -> f64 {
        self.last_out
    }

    /// 处理一帧原始位移，返回补偿后的位移
    pub fn step(&mut self, dx: f64, dy: f64) -> (f64, f64) {
        let mut ox = dx;
        let mut oy = dy;
        self.bx[self.head] = dx;
        self.by[self.head] = dy;
        self.head = (self.head + 1) & 63;
        if self.n < 64 {
            self.n += 1;
        }
        let w = self.cfg.win as usize;
        if self.n < 2 * w || !self.cfg.enable {
            return (ox, oy);
        }
        let mut ax = 0.0;
        let mut ay = 0.0;
        let mut px = 0.0;
        let mut py = 0.0;
        for k in 0..w {
            let ia = (self.head + 64 - 1 - k) & 63;
            let ib = (self.head + 64 - 1 - w - k) & 63;
            ax += self.bx[ia];
            ay += self.by[ia];
            px += self.bx[ib];
            py += self.by[ib];
        }
        if ((ax * ax + ay * ay).sqrt() / w as f64) < self.cfg.gate_counts {
            return (ox, oy);
        }
        let mut d = ay.atan2(ax) - py.atan2(px);
        while d > PI {
            d -= 2.0 * PI;
        }
        while d < -PI {
            d += 2.0 * PI;
        }
        self.omega = d / w as f64;
        self.phi = self.phi * (1.0 - self.cfg.phi_leak) + self.omega;
        let lim = self.cfg.phi_max_deg * PI / 180.0;
        self.phi = self.phi.clamp(-lim, lim);

        let r_counts = self.cfg.r_mm * self.cfg.dpi / 25.4;
        let a = self.cfg.r_dir_deg * PI / 180.0 + self.phi;
        let rx = r_counts * a.cos();
        let ry = r_counts * a.sin();
        ox = dx - (-self.omega * ry);
        oy = dy - (self.omega * rx);
        self.last_out = (ox * ox + oy * oy).sqrt();
        (ox, oy)
    }
}

/// 合成一段带角速度的测试轨迹（用于页面里的评估预览，无需真机数据）
pub fn synth_track(frames: usize, dpi: f64, r_mm: f64, omega_per_frame: f64, speed: f64) -> Vec<(f64, f64)> {
    let r_counts = r_mm * dpi / 25.4;
    let mut phi = 0.0;
    let mut out = Vec::with_capacity(frames);
    for _ in 0..frames {
        phi += omega_per_frame;
        let vx = speed * (r_counts * phi).cos() + omega_per_frame * r_counts * (phi + PI / 2.0).cos();
        let vy = speed * (r_counts * phi).sin() + omega_per_frame * r_counts * (phi + PI / 2.0).sin();
        out.push((vx, vy));
    }
    out
}

/// 把一段轨迹跑过滤波器，返回 (原始累计, 补偿后累计, 相对误差%)
pub fn evaluate(track: &[(f64, f64)], cfg: Config) -> (f64, f64, f64) {
    let mut f = Filter::new(cfg);
    let mut raw = 0.0;
    let mut out = 0.0;
    for (dx, dy) in track {
        let (ox, oy) = f.step(*dx, *dy);
        raw += (dx * dx + dy * dy).sqrt();
        out += (ox * ox + oy * oy).sqrt();
    }
    let err = if raw > 1e-9 {
        (out - raw).abs() / raw * 100.0
    } else {
        0.0
    };
    (raw, out, err)
}
