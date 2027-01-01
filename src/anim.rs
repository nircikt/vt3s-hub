//! 统一动效内核 —— 指数趋近（exponential smoothing）。
//!
//! 为什么不用「固定时长插值」：界面里的任何值都可能在动画途中被再次改写
//! （拖动滑杆、快速连点、来回 hover）。指数趋近每一帧都从「当前实际位置」
//! 朝新目标走，中途换目标不会回跳、不会重新计时，这是丝滑的关键。
//!
//! `tau` 是时间常数：每过 `tau` 秒走掉剩余距离的 63%。
//!   - 0.02s ≈ 一帧贴到目标：按下、拖动时几乎零延迟（极限跟手）
//!   - 0.05s ≈ 三帧收尾：hover、开关、选中胶囊柔和但不拖沓
//!
//! 所有缓动值都存放在 egui 的临时记忆里，按 `Id` 区分；动画未结束时
//! 主动 `request_repaint`，跑满显示器刷新率，静止后不再空转。

use eframe::egui::{Color32, Id, Response, Ui};

/// 差值小于这个数就直接吸附到目标，避免无限逼近导致永远重绘。
const SNAP: f32 = 0.0006;

/// 朝 `target` 平滑逼近，返回本帧的当前值。
pub fn ease(ui: &Ui, id: Id, target: f32, tau: f32) -> f32 {
    // stable_dt 在「上一帧没有请求重绘」时会退回 predicted_dt（≈1/60），
    // 所以从静止状态重新动起来也不会因为空转时长而瞬跳。
    let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.05);
    let mut cur = ui
        .memory(|m| m.data.get_temp::<f32>(id))
        .unwrap_or(target);
    let diff = target - cur;
    if diff.abs() <= SNAP || tau <= 0.0001 {
        cur = target;
    } else {
        cur += diff * (1.0 - (-dt / tau).exp());
        if (target - cur).abs() <= SNAP {
            cur = target;
        }
        ui.ctx().request_repaint();
    }
    ui.memory_mut(|m| m.data.insert_temp(id, cur));
    cur
}

/// 与 `ease` 相同，但按真实帧间隔推进动画：鼠标静止后 egui 停止重绘，
/// 下一帧 `stable_dt` 会退回约 1/60s；若仍用稳定步长，切页胶囊会在鼠标
/// 重新移动时从旧位置重新滑一段，表现为导航高亮与文字错位。这里用真实
/// 墙钟时间追赶目标，静止多久就直接落到终点。
pub fn ease_wall(ui: &Ui, id: Id, target: f32, tau: f32) -> f32 {
    let now = ui.input(|i| i.time);
    let mut cur = ui
        .memory(|m| m.data.get_temp::<f32>(id))
        .unwrap_or(target);
    let diff = target - cur;
    if diff.abs() <= SNAP || tau <= 0.0001 {
        cur = target;
    } else {
        let last = ui
            .memory(|m| m.data.get_temp::<f64>(id.with("wall")))
            .unwrap_or(now);
        let dt = ((now - last).max(0.0).clamp(0.0, 0.5)) as f32;
        cur += diff * (1.0 - (-dt / tau).exp());
        if (target - cur).abs() <= SNAP {
            cur = target;
        }
        ui.ctx().request_repaint();
    }
    ui.memory_mut(|m| {
        m.data.insert_temp(id, cur);
        m.data.insert_temp(id.with("wall"), now);
    });
    cur
}

/// 0..1 的开关量缓动（switch / hover / 选中态都用它）。
pub fn ease_on(ui: &Ui, id: Id, on: bool, tau: f32) -> f32 {
    ease(ui, id, if on { 1.0 } else { 0.0 }, tau)
}

/// 按压缩放：按下立刻缩，松开稍慢地弹回，形成「按得动」的物理反馈。
pub fn press_scale(ui: &Ui, id: Id, resp: &Response, pressed: f32) -> f32 {
    let down = resp.is_pointer_button_down_on();
    let tau = if down { 0.012 } else { 0.055 };
    ease(ui, id, if down { pressed } else { 1.0 }, tau)
}

pub fn press_scale_wall(ui: &Ui, id: Id, resp: &Response, pressed: f32) -> f32 {
    let down = resp.is_pointer_button_down_on();
    let tau = if down { 0.012 } else { 0.055 };
    ease_wall(ui, id, if down { pressed } else { 1.0 }, tau)
}

/// 线性插值。
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 颜色插值（sRGB 直接插值，和设计稿过渡一致）。
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

/// 长按连发：按下即触发一次，按住超过 `delay` 后每 `interval` 秒再触发。
/// 松开时不再补一次，避免「按住调完又跳一格」。
///
/// 返回本帧是否应当执行一次步进。
pub fn hold_repeat(ui: &Ui, resp: &Response, delay: f32, interval: f32) -> bool {
    #[derive(Clone, Copy, Default)]
    struct Hold {
        last: f64,
        fired: bool,
    }

    let id = resp.id.with("hold");
    let now = ui.input(|i| i.time);
    let mut st = ui
        .memory(|m| m.data.get_temp::<Hold>(id))
        .unwrap_or(Hold {
            last: 0.0,
            fired: false,
        });

    if resp.is_pointer_button_down_on() {
        if !st.fired {
            st.fired = true;
            st.last = now + delay as f64;
            ui.memory_mut(|m| m.data.insert_temp(id, st));
            return true;
        }
        if now >= st.last {
            st.last = now + interval.max(0.008) as f64;
            ui.memory_mut(|m| m.data.insert_temp(id, st));
            ui.ctx().request_repaint();
            return true;
        }
        ui.memory_mut(|m| m.data.insert_temp(id, st));
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
        return false;
    }

    ui.memory_mut(|m| m.data.remove_temp::<Hold>(id));
    resp.clicked() && !st.fired
}
