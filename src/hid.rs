//! 雷柏 VT3S（VID 24AE）HID 桥接层 —— 纯 Win32 API，零第三方依赖。
//!
//! 端点模型（真机 24AE:1411 实测）：
//!   * 控制端点  UsagePage 0xFF00 / Usage 0x000E，输出报告 33 字节，报文 ID 0x06
//!   * 特征端点  UsagePage 0xFF00 / Usage 0x000F，特征报告 33 字节，报文 ID 0x08
//!   * 状态端点  UsagePage 0xFF00 / Usage 0x0002，输入报告 19 字节，报文 ID 0x07
//!
//! 报文帧（33 字节，buf[0] = 报文 ID）：
//!   读   06 A5 A4 <len> <addr> <bank> 00 00 00 ...
//!   解锁 06 A5 A3 00 00 ...
//!   写   06 A5 A5 <len> <addr> <bank> 00 00 <data...>
//!   应答 Feature 0x08：ACK 在 [0]，数据从 [4] 起（Windows 的 HidD_GetFeature 无报告 ID 偏移）
//!
//! 安全边界：只读写鼠标 HID 厂商寄存器；不加载驱动、不注入进程、不挂钩、不拦截输入。

use crate::model::{DeviceStatus, Snap};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------- Win32 声明
type Handle = *mut c_void;

const INVALID_HANDLE: Handle = -1isize as Handle;
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const OPEN_EXISTING: u32 = 3;
const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;
const DIGCF_PRESENT: u32 = 0x0000_0002;
const DIGCF_DEVICEINTERFACE: u32 = 0x0000_0010;
const ERROR_IO_PENDING: u32 = 997;
const WAIT_OBJECT_0: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

const HID_INTERFACE_GUID: Guid = Guid {
    d1: 0x4D1E_55B2,
    d2: 0xF16F,
    d3: 0x11CF,
    d4: [0x88, 0xCB, 0x00, 0x11, 0x11, 0x00, 0x00, 0x30],
};

/// HID 设备接口 GUID 的字符串形式，用来按注册表实例拼出 `\\?\hid#...#{guid}` 路径
const HID_IFACE_GUID_STR: &str = "{4d1e55b2-f16f-11cf-88cb-001111000030}";

#[repr(C)]
struct SpDevInterfaceData {
    cb_size: u32,
    interface_class_guid: Guid,
    flags: u32,
    reserved: usize,
}

#[repr(C)]
struct SpDevInterfaceDetailW {
    cb_size: u32,
    device_path: [u16; 1],
}

#[repr(C)]
struct HiddAttributes {
    size: u32,
    vendor_id: u16,
    product_id: u16,
    version_number: u16,
}

#[repr(C)]
struct HidpCaps {
    usage: u16,
    usage_page: u16,
    input_report_byte_length: u16,
    output_report_byte_length: u16,
    feature_report_byte_length: u16,
    reserved: [u16; 17],
    number_link_collection_nodes: u16,
    number_input_button_caps: u16,
    number_input_value_caps: u16,
    number_input_data_indices: u16,
    number_output_button_caps: u16,
    number_output_value_caps: u16,
    number_output_data_indices: u16,
    number_feature_button_caps: u16,
    number_feature_value_caps: u16,
    number_feature_data_indices: u16,
}

#[repr(C)]
struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    h_event: Handle,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(
        path: *const u16,
        access: u32,
        share: u32,
        sa: *const c_void,
        disposition: u32,
        flags: u32,
        template: Handle,
    ) -> Handle;
    fn CloseHandle(h: Handle) -> i32;
    fn WriteFile(h: Handle, buf: *const u8, len: u32, written: *mut u32, ov: *mut Overlapped) -> i32;
    fn ReadFile(h: Handle, buf: *mut u8, len: u32, read: *mut u32, ov: *mut Overlapped) -> i32;
    fn GetLastError() -> u32;
    fn GetOverlappedResult(h: Handle, ov: *const Overlapped, transferred: *mut u32, wait: i32) -> i32;
    fn CancelIoEx(h: Handle, ov: *const Overlapped) -> i32;
    fn CreateEventW(sa: *const c_void, manual: i32, initial: i32, name: *const u16) -> Handle;
    fn ResetEvent(h: Handle) -> i32;
    fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
    fn Sleep(ms: u32);
}

#[link(name = "setupapi")]
extern "system" {
    fn SetupDiGetClassDevsW(
        class_guid: *const Guid,
        enumerator: *const u16,
        parent: Handle,
        flags: u32,
    ) -> Handle;
    fn SetupDiEnumDeviceInterfaces(
        set: Handle,
        dev_info: *const c_void,
        class_guid: *const Guid,
        index: u32,
        data: *mut SpDevInterfaceData,
    ) -> i32;
    fn SetupDiGetDeviceInterfaceDetailW(
        set: Handle,
        did: *const SpDevInterfaceData,
        detail: *mut SpDevInterfaceDetailW,
        size: u32,
        required: *mut u32,
        dev_info: *mut c_void,
    ) -> i32;
    fn SetupDiDestroyDeviceInfoList(set: Handle) -> i32;
}

#[link(name = "hid")]
extern "system" {
    fn HidD_GetAttributes(h: Handle, attrs: *mut HiddAttributes) -> i32;
    fn HidD_GetPreparsedData(h: Handle, preparsed: *mut *mut c_void) -> i32;
    fn HidD_FreePreparsedData(preparsed: *mut c_void) -> i32;
    fn HidP_GetCaps(preparsed: *const c_void, caps: *mut HidpCaps) -> i32;
    fn HidD_GetFeature(h: Handle, buf: *mut u8, len: u32) -> i32;
    fn HidD_SetOutputReport(h: Handle, buf: *const u8, len: u32) -> i32;
}

// ---------------------------------------------------------------- 协议常量
pub const VENDOR_ID: u16 = 0x24AE;
const REPORT_BYTES: usize = 33;
const MAX_PAYLOAD: usize = 25;
const REPORT_ID_CONTROL: u8 = 0x06;
const REPORT_ID_FEATURE: u8 = 0x08;
const REPORT_ID_STATUS: u8 = 0x07;
const FRAME_TAG: u8 = 0xA5;
const CMD_UNLOCK: u8 = 0xA3;
const CMD_READ: u8 = 0xA4;
const CMD_WRITE: u8 = 0xA5;
const FEATURE_DATA_OFFSET: usize = 4;
const GROUP_BANK: u8 = 0x01;
const GROUP_ADDR: u8 = 0x0C;
const CMD_RECEIVER_VERSION: u8 = 0xB0;

const SETTLE_UNLOCK_MS: u32 = 30;
const SETTLE_WRITE_MS: u32 = 30;
const SETTLE_READ_MS: u32 = 20;
const READ_CMD_TRIES: usize = 4;
const READ_POLLS: usize = 12;
const WRITE_TRIES: usize = 3;

// ---------------------------------------------------------------- 接口枚举
struct Iface {
    path: Vec<u16>,
    pid: u16,
    usage_page: u16,
    usage: u16,
    in_len: u16,
    out_len: u16,
    feat_len: u16,
    read_ok: bool,
    write_ok: bool,
}

fn open_device(path: &[u16], access: u32, flags: u32) -> Handle {
    // 设备路径必须自带结尾 NUL：枚举出来的 path 都不含 NUL，
    // 直接把 as_ptr() 交给 CreateFileW 会读到堆里的垃圾字节，导致状态端点打开失败。
    let mut buf: Vec<u16> = Vec::with_capacity(path.len() + 1);
    buf.extend_from_slice(path);
    if buf.last() != Some(&0) {
        buf.push(0);
    }
    unsafe {
        CreateFileW(
            buf.as_ptr(),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            flags,
            std::ptr::null_mut(),
        )
    }
}

fn parse_path_ids(path: &[u16]) -> Option<(u16, u16)> {
    let low: String = String::from_utf16_lossy(path).to_lowercase();
    let vpos = low.find("vid_")?;
    let ppos = low.find("pid_")?;
    let vid = u16::from_str_radix(&low[vpos + 4..vpos + 8], 16).ok()?;
    let pid = u16::from_str_radix(&low[ppos + 4..ppos + 8], 16).ok()?;
    Some((vid, pid))
}

fn enumerate() -> Vec<Iface> {
    let mut out = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsW(
            &HID_INTERFACE_GUID,
            std::ptr::null(),
            std::ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        );
        if set == INVALID_HANDLE {
            return out;
        }
        let mut index = 0u32;
        loop {
            let mut did = SpDevInterfaceData {
                cb_size: std::mem::size_of::<SpDevInterfaceData>() as u32,
                interface_class_guid: HID_INTERFACE_GUID,
                flags: 0,
                reserved: 0,
            };
            if SetupDiEnumDeviceInterfaces(set, std::ptr::null(), &HID_INTERFACE_GUID, index, &mut did)
                == 0
            {
                break;
            }
            index += 1;
            let mut needed = 0u32;
            SetupDiGetDeviceInterfaceDetailW(
                set,
                &did,
                std::ptr::null_mut(),
                0,
                &mut needed,
                std::ptr::null_mut(),
            );
            if needed == 0 {
                continue;
            }
            let mut buf = vec![0u8; needed as usize];
            let detail = buf.as_mut_ptr() as *mut SpDevInterfaceDetailW;
            (*detail).cb_size = std::mem::size_of::<SpDevInterfaceDetailW>() as u32;
            if SetupDiGetDeviceInterfaceDetailW(
                set,
                &did,
                detail,
                needed,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) == 0
            {
                continue;
            }
            // device_path 是紧接着 cb_size 的宽字符串
            let base = detail as *const u8;
            let path_ptr = base.add(std::mem::size_of::<u32>()) as *const u16;
            let mut len = 0usize;
            while *path_ptr.add(len) != 0 {
                len += 1;
            }
            let path: Vec<u16> = std::slice::from_raw_parts(path_ptr, len).to_vec();
            let Some((vid, _pid)) = parse_path_ids(&path) else {
                continue;
            };
            if vid != VENDOR_ID {
                continue;
            }

            let mut handle = open_device(&path, GENERIC_READ | GENERIC_WRITE, 0);
            let mut read_ok = handle != INVALID_HANDLE;
            let mut write_ok = handle != INVALID_HANDLE;
            if handle == INVALID_HANDLE {
                handle = open_device(&path, GENERIC_READ, 0);
                read_ok = handle != INVALID_HANDLE;
                write_ok = false;
            }
            if handle == INVALID_HANDLE {
                handle = open_device(&path, GENERIC_WRITE, 0);
                read_ok = false;
                write_ok = handle != INVALID_HANDLE;
            }
            if handle == INVALID_HANDLE {
                // 官方 A HUB 同时运行时 RW/R/W 都可能被拒，但 0 权限句柄仍能取到 HID 能力，
                // 端点挑选只依赖 usage 与报告长度，所以这一级兜底足够。
                handle = open_device(&path, 0, 0);
                read_ok = false;
                write_ok = false;
            }
            if handle == INVALID_HANDLE {
                continue;
            }
            let mut attrs = HiddAttributes {
                size: std::mem::size_of::<HiddAttributes>() as u32,
                vendor_id: 0,
                product_id: 0,
                version_number: 0,
            };
            if HidD_GetAttributes(handle, &mut attrs) == 0 || attrs.vendor_id != VENDOR_ID {
                CloseHandle(handle);
                continue;
            }
            let mut info = Iface {
                path,
                pid: attrs.product_id,
                usage_page: 0,
                usage: 0,
                in_len: 0,
                out_len: 0,
                feat_len: 0,
                read_ok,
                write_ok,
            };
            let mut preparsed: *mut c_void = std::ptr::null_mut();
            if HidD_GetPreparsedData(handle, &mut preparsed) != 0 && !preparsed.is_null() {
                let mut caps = std::mem::zeroed::<HidpCaps>();
                if HidP_GetCaps(preparsed, &mut caps) >= 0 {
                    info.usage = caps.usage;
                    info.usage_page = caps.usage_page;
                    info.in_len = caps.input_report_byte_length;
                    info.out_len = caps.output_report_byte_length;
                    info.feat_len = caps.feature_report_byte_length;
                }
                HidD_FreePreparsedData(preparsed);
            }
            CloseHandle(handle);
            out.push(info);
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}

/// SetupAPI 在官方 A HUB 占用设备时偶尔只吐出部分子接口（col01..col04），
/// 但同一父实例的其余 col 依然可以打开。这里按路径模板反推 col 与实例号逐个试探，
/// 把缺的端点补回列表，避免界面误报「未检测到设备」。
fn synthesize_siblings(all: &mut Vec<Iface>) {
    let Some(tpl) = all.iter().find(|i| i.pid != 0).map(|i| i.path.clone()) else {
        return;
    };
    let s = String::from_utf16_lossy(&tpl);
    let low = s.to_lowercase();
    let Some(cpos) = low.rfind("col") else { return };
    let Some(gpos) = low.rfind("#{") else { return };
    if gpos < cpos + 7 {
        return;
    }
    let inst_start = gpos - 4;
    if !s.is_char_boundary(cpos) || !s.is_char_boundary(inst_start) || !s.is_char_boundary(gpos) {
        return;
    }
    let prefix = &s[..cpos];
    let mid = &s[cpos + 5..inst_start];
    let guid = &s[gpos..];
    let mut cand: Vec<Iface> = Vec::new();
    for col in 1u32..=0x0f {
        for inst in 0u32..=0x0f {
            let path_s = format!("{}col{:02x}{}{:04x}{}", prefix, col, mid, inst, guid);
            if path_s == s {
                continue;
            }
            let mut path: Vec<u16> = path_s.encode_utf16().collect();
            path.push(0);
            if let Some(info) = probe_iface(path) {
                cand.push(info);
            }
        }
    }
    all.extend(cand);
}

/// 从注册表 `HKLM\SYSTEM\CurrentControlSet\Enum\HID` 直接列出本机所有 VID 24AE 的
/// 顶层集合实例，拼成设备接口路径逐个探测。
///
/// SetupAPI 的 GUID_DEVINTERFACE_HID 枚举在本机只返回 3 个接口（col01..col03），
/// vendor 集合（col05 控制 / col06 特征 / col09 状态）全都漏掉，导致电量读不到；
/// 注册表里的 HID\VID_24AE&PID_1411&MI_0x&Col0x 实例是完整的，这条路径既准确又快。
fn enumerate_pnp() -> Vec<Iface> {
    let mut out = Vec::new();
    let Ok(root) = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey("SYSTEM\\CurrentControlSet\\Enum\\HID")
    else {
        return out;
    };
    for name in root.enum_keys().flatten() {
        let low = name.to_lowercase();
        if !low.contains("vid_24ae") {
            continue;
        }
        let Ok(sub) = root.open_subkey(&name) else {
            continue;
        };
        for inst in sub.enum_keys().flatten() {
            let path_s = format!(
                "\\\\?\\hid#{}#{}#{}",
                low,
                inst.to_lowercase(),
                HID_IFACE_GUID_STR
            );
            let mut path: Vec<u16> = path_s.encode_utf16().collect();
            path.push(0);
            if let Some(info) = probe_iface(path) {
                out.push(info);
            }
        }
    }
    out
}

/// 打开一个候选路径读出 HID 能力；路径不存在或 VID 不符就返回 None。
fn probe_iface(path: Vec<u16>) -> Option<Iface> {
    unsafe {
        let handle = open_device(&path, 0, 0);
        if handle == INVALID_HANDLE {
            return None;
        }
        let mut attrs = HiddAttributes {
            size: std::mem::size_of::<HiddAttributes>() as u32,
            vendor_id: 0,
            product_id: 0,
            version_number: 0,
        };
        if HidD_GetAttributes(handle, &mut attrs) == 0 || attrs.vendor_id != VENDOR_ID {
            CloseHandle(handle);
            return None;
        }
        let mut info = Iface {
            path: path[..path.len() - 1].to_vec(),
            pid: attrs.product_id,
            usage_page: 0,
            usage: 0,
            in_len: 0,
            out_len: 0,
            feat_len: 0,
            read_ok: false,
            write_ok: false,
        };
        let mut preparsed: *mut c_void = std::ptr::null_mut();
        if HidD_GetPreparsedData(handle, &mut preparsed) != 0 && !preparsed.is_null() {
            let mut caps = std::mem::zeroed::<HidpCaps>();
            if HidP_GetCaps(preparsed, &mut caps) >= 0 {
                info.usage = caps.usage;
                info.usage_page = caps.usage_page;
                info.in_len = caps.input_report_byte_length;
                info.out_len = caps.output_report_byte_length;
                info.feat_len = caps.feature_report_byte_length;
            }
            HidD_FreePreparsedData(preparsed);
        }
        CloseHandle(handle);
        Some(info)
    }
}

/// 是否已经枚举出完整的控制 + 特征通道
fn has_full_channel(all: &[Iface]) -> bool {
    let ctrl = all.iter().any(|i| {
        i.usage_page == 0xFF00 && i.usage == 0x000E && i.out_len as usize >= REPORT_BYTES
    });
    let feat = all.iter().any(|i| {
        i.usage_page == 0xFF00 && i.usage == 0x000F && i.feat_len as usize >= REPORT_BYTES
    });
    ctrl && feat
}

/// 是否已经有状态（电量）输入通道
fn has_status_channel(all: &[Iface]) -> bool {
    all.iter()
        .any(|i| i.usage_page == 0xFF00 && i.usage == 0x0002 && i.in_len >= 9)
}

/// 汇总所有能打开的接口：SetupAPI → 注册表实例（补 vendor 集合）→ 同父实例暴力补齐。
/// 前两级就够用时不会进入最慢的暴力探测，启动耗时因此从数秒降到毫秒级。
fn collect_all() -> Vec<Iface> {
    let mut all = enumerate();
    if !has_full_channel(&all) || !has_status_channel(&all) {
        for info in enumerate_pnp() {
            if !all.iter().any(|i| i.path == info.path) {
                all.push(info);
            }
        }
    }
    if !has_full_channel(&all) || !has_status_channel(&all) {
        synthesize_siblings(&mut all);
    }
    all
}

fn pick_control<'a>(group: &[&'a Iface]) -> Option<&'a Iface> {
    // 首选 usage 0x0E + 33 字节输出报告（VT3S 真机端点）
    group
        .iter()
        .find(|i| i.usage_page == 0xFF00 && i.usage == 0x000E && i.out_len as usize >= REPORT_BYTES)
        .or_else(|| {
            group
                .iter()
                .find(|i| i.usage_page == 0xFF00 && i.out_len as usize >= REPORT_BYTES)
        })
        .or_else(|| {
            group.iter().find(|i| {
                i.out_len as usize >= REPORT_BYTES
                    && (path_has(&i.path, "mi_01") || path_has(&i.path, "mi_00"))
            })
        })
        .copied()
}

fn pick_feature<'a>(group: &[&'a Iface]) -> Option<&'a Iface> {
    group
        .iter()
        .find(|i| {
            i.usage_page == 0xFF00 && i.usage == 0x000F && i.feat_len as usize >= REPORT_BYTES
        })
        .or_else(|| {
            group
                .iter()
                .find(|i| i.feat_len as usize >= REPORT_BYTES && i.usage != 0x000E)
        })
        .copied()
}

fn pick_status<'a>(group: &[&'a Iface]) -> Option<&'a Iface> {
    group
        .iter()
        .find(|i| i.usage_page == 0xFF00 && i.usage == 0x0002 && i.in_len >= 19)
        .or_else(|| {
            // 兜底必须排除控制/特征端点，否则会把 33 字节的输出端点当成状态通道
            group.iter().find(|i| {
                i.usage_page == 0xFF00
                    && i.in_len >= 9
                    && i.in_len <= 64
                    && i.usage != 0x000E
                    && i.usage != 0x000F
            })
        })
        .copied()
}

fn path_has(path: &[u16], needle: &str) -> bool {
    String::from_utf16_lossy(path)
        .to_lowercase()
        .contains(needle)
}

// ---------------------------------------------------------------- 桥接
pub struct Hid {
    ctrl: Handle,
    feature: Handle,
    #[allow(dead_code)]
    pub pid: u16,
    pub status_path: Option<Vec<u16>>,
}

// 句柄只在单一工作线程内使用；指针本身不参与跨线程共享，这里仅解除编译器限制。
unsafe impl Send for Hid {}

impl Drop for Hid {
    fn drop(&mut self) {
        unsafe {
            if self.ctrl != INVALID_HANDLE {
                CloseHandle(self.ctrl);
            }
            if self.feature != INVALID_HANDLE {
                CloseHandle(self.feature);
            }
        }
    }
}

impl Hid {
    pub fn open() -> Result<Hid, String> {
        // 注册表补齐后一次就能拿全端点，重试只为覆盖接收器刚插上/刚从休眠唤醒的瞬间
        let mut last_err = String::new();
        for attempt in 0..3 {
            match Hid::open_once() {
                Ok(dev) => return Ok(dev),
                Err(e) => {
                    last_err = e;
                    if attempt < 2 {
                        unsafe { Sleep(120) };
                    }
                }
            }
        }
        Err(last_err)
    }

    fn open_once() -> Result<Hid, String> {
        let all = collect_all();
        if all.is_empty() {
            return Err("未检测到雷柏设备（VID 24AE）。请确认鼠标已连接，或接收器已插入 USB。".into());
        }
        // collect_all 已经把注册表实例整进来，这里不再需要二次补齐
        let mut order: Vec<u16> = vec![0x1411, 0x1410, 0x1406, 0x4606, 0x4611];
        for i in &all {
            if !order.contains(&i.pid) {
                order.push(i.pid);
            }
        }
        let mut tried: Vec<String> = Vec::new();
        for wanted in order {
            let group: Vec<&Iface> = all.iter().filter(|i| i.pid == wanted).collect();
            if group.is_empty() {
                continue;
            }
            let (Some(control), Some(feature)) = (pick_control(&group), pick_feature(&group)) else {
                tried.push(format!("PID {:04X}（端点不全）", wanted));
                continue;
            };
            let ctrl = open_first(
                &control.path,
                &[GENERIC_READ | GENERIC_WRITE, GENERIC_WRITE, GENERIC_READ],
            );
            let feat = open_first(
                &feature.path,
                &[GENERIC_READ | GENERIC_WRITE, GENERIC_READ, GENERIC_WRITE],
            );
            if ctrl == INVALID_HANDLE || feat == INVALID_HANDLE {
                unsafe {
                    if ctrl != INVALID_HANDLE {
                        CloseHandle(ctrl);
                    }
                    if feat != INVALID_HANDLE {
                        CloseHandle(feat);
                    }
                }
                tried.push(format!("PID {:04X}（句柄打开失败）", wanted));
                continue;
            }
            let status_path = pick_status(&group).map(|i| i.path.clone());
            return Ok(Hid {
                ctrl,
                feature: feat,
                pid: wanted,
                status_path,
            });
        }
        Err(format!("找到 VID 24AE 设备但无法建立配置通道：{}", tried.join("、")))
    }

    fn read_feature_report(&self) -> Option<[u8; REPORT_BYTES]> {
        let mut buf = [0u8; REPORT_BYTES];
        buf[0] = REPORT_ID_FEATURE;
        let ok = unsafe { HidD_GetFeature(self.feature, buf.as_mut_ptr(), REPORT_BYTES as u32) };
        if ok == 0 {
            None
        } else {
            Some(buf)
        }
    }

    fn send_frame(&self, frame: &[u8; REPORT_BYTES]) -> Result<(), String> {
        let mut written = 0u32;
        let ok = unsafe {
            WriteFile(
                self.ctrl,
                frame.as_ptr(),
                REPORT_BYTES as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 || written as usize != REPORT_BYTES {
            return Err(format!(
                "写入控制端点失败（Win32 {}）",
                unsafe { GetLastError() }
            ));
        }
        Ok(())
    }

    pub fn unlock(&self) -> Result<(), String> {
        let mut frame = [0u8; REPORT_BYTES];
        frame[0] = REPORT_ID_CONTROL;
        frame[1] = FRAME_TAG;
        frame[2] = CMD_UNLOCK;
        self.send_frame(&frame)?;
        unsafe { Sleep(SETTLE_UNLOCK_MS) };
        Ok(())
    }

    #[allow(unused_assignments)]
    pub fn read(&self, bank: u8, addr: u8, len: usize) -> Result<Vec<u8>, String> {
        if len == 0 || len > MAX_PAYLOAD {
            return Err(format!("读长度 {} 超出 1..25", len));
        }
        let mut last = String::new();
        for _ in 0..READ_CMD_TRIES {
            let mut frame = [0u8; REPORT_BYTES];
            frame[0] = REPORT_ID_CONTROL;
            frame[1] = FRAME_TAG;
            frame[2] = CMD_READ;
            frame[3] = len as u8;
            frame[4] = addr;
            frame[5] = bank;
            self.send_frame(&frame)?;
            for poll in 0..READ_POLLS {
                unsafe { Sleep(if poll == 0 { SETTLE_READ_MS } else { 10 }) };
                let Some(report) = self.read_feature_report() else {
                    continue;
                };
                match report[0] {
                    0x02 => continue, // 设备忙
                    0x01 => {
                        if FEATURE_DATA_OFFSET + len > report.len() {
                            return Err("应答长度不足".into());
                        }
                        return Ok(report[FEATURE_DATA_OFFSET..FEATURE_DATA_OFFSET + len].to_vec());
                    }
                    ack => {
                        last = format!("读应答异常 ACK=0x{:02X}（bank {:02X} addr {:02X}）", ack, bank, addr)
                    }
                }
                if !last.is_empty() {
                    return Err(last);
                }
            }
            unsafe { Sleep(30) };
        }
        Err(format!(
            "读应答超时（bank {:02X} addr {:02X} len {}）",
            bank, addr, len
        ))
    }

    pub fn write(&self, bank: u8, addr: u8, data: &[u8]) -> Result<(), String> {
        if data.is_empty() || data.len() > MAX_PAYLOAD {
            return Err(format!("写长度 {} 超出 1..25", data.len()));
        }
        let mut actual = Vec::new();
        for _ in 0..WRITE_TRIES {
            self.unlock()?;
            let mut frame = [0u8; REPORT_BYTES];
            frame[0] = REPORT_ID_CONTROL;
            frame[1] = FRAME_TAG;
            frame[2] = CMD_WRITE;
            frame[3] = data.len() as u8;
            frame[4] = addr;
            frame[5] = bank;
            frame[8..8 + data.len()].copy_from_slice(data);
            self.send_frame(&frame)?;
            unsafe { Sleep(SETTLE_WRITE_MS) };
            if let Ok(back) = self.read(bank, addr, data.len()) {
                if back == data {
                    return Ok(());
                }
                actual = back;
            }
            unsafe { Sleep(20) };
        }
        Err(format!(
            "写入回读校验失败（bank {:02X} addr {:02X} 期望 {} 实际 {}）",
            bank,
            addr,
            hex(data),
            if actual.is_empty() {
                "无应答".to_string()
            } else {
                hex(&actual)
            }
        ))
    }

    /// 重试读：刚握完手或设备正忙时第一帧很容易丢应答，多试几次再报错
    fn read_retry(&self, bank: u8, addr: u8, len: usize, tries: usize) -> Result<Vec<u8>, String> {
        let mut last = String::new();
        for i in 0..tries {
            match self.read(bank, addr, len) {
                Ok(v) => return Ok(v),
                Err(e) => {
                    last = e;
                    unsafe { Sleep(40 + i as u32 * 60) };
                    let _ = self.unlock();
                }
            }
        }
        Err(last)
    }

    /// 官方 A HUB VT_nrf54L 固件版本命令（只读 33 字节通道）：
    /// 06 B0 <sub> 00... → Feature 08: ACK 01 + 4 字节小端版本 + chipID 等。
    /// sub=0 为 USB 版本，sub=1 为透传/主控版本。
    fn read_fw_version(&self, sub: u8) -> Result<(String, u8, u8), String> {
        let mut frame = [0u8; REPORT_BYTES];
        frame[0] = REPORT_ID_CONTROL;
        frame[1] = CMD_RECEIVER_VERSION;
        frame[2] = sub;
        let mut last = String::new();
        for _ in 0..3 {
            if let Err(e) = self.send_frame(&frame) {
                last = e;
                continue;
            }
            for poll in 0..16 {
                unsafe { Sleep(if poll == 0 { 20 } else { 15 }) };
                let Some(report) = self.read_feature_report() else { continue };
                if report[0] == 0x02 {
                    continue;
                }
                if report[0] != 0x01 {
                    last = format!("固件版本 ACK=0x{:02X}", report[0]);
                    break;
                }
                if report.len() < 9 {
                    return Err("固件版本应答长度不足".into());
                }
                let raw = u32::from_le_bytes([report[1], report[2], report[3], report[4]]);
                if raw == 0 || raw >= 100_000 {
                    return Err(format!("固件版本数值异常：{raw}"));
                }
                let ver = format!("V{}.{:02}", raw / 100, raw % 100);
                return Ok((ver, report[7], report[8]));
            }
            unsafe { Sleep(40) };
        }
        Err(if last.is_empty() { "固件版本应答超时".into() } else { last })
    }

    /// 读整份配置快照（顺序与官方写入依赖链一致）
    pub fn snapshot(&self) -> Result<(Snap, DeviceStatus), String> {
        // 先解锁再读：A HUB 同时在跑时，握手后第一帧经常被设备吞掉
        self.unlock()?;
        let mut snap = Snap::default();
        let group_raw = self.read_retry(GROUP_BANK, GROUP_ADDR, 1, 4)?;
        snap.active_group = if group_raw[0] <= 2 { group_raw[0] as i32 } else { 1 };
        snap.bank = 0x08 + 4 * snap.active_group as u8;
        let bank = snap.bank;

        let count = self.read(bank, 0x96, 1)?;
        snap.slot_count_raw = count[0];
        let slots = ((count[0] as usize) + 1).clamp(1, 7);
        let table_len = slots * 2;
        snap.dpi_table_x = self.read(bank, 0x88, table_len)?;
        snap.dpi_table_y = self.read(bank, 0xC8, table_len)?;

        let singles: [(u8, &str); 13] = [
            (0x80, "polling"),
            (0x81, "scan"),
            (0x84, "lod"),
            (0x85, "motion_sync"),
            (0x98, "active_index"),
            (0xC0, "debounce"),
            (0xC1, "lift_delay"),
            (0xC2, "sleep"),
            (0xC3, "corrections"),
            (0xC4, "angle"),
            (0xC5, "glass"),
            (0xD8, "rf_strength"),
            (0xD9, "low_battery"),
        ];
        for (addr, key) in singles {
            let v = self
                .read(bank, addr, 1)
                .map_err(|e| format!("{}（配置项 {:02X}:{:02X}）", e, bank, addr))?;
            snap.set_single(key, v[0]);
        }
        let blob = self
            .read(bank, 0xDC, 7)
            .map_err(|e| format!("性能参数读取失败：{}", e))?;
        snap.performance_blob.copy_from_slice(&blob[..7]);

        if let Ok(v) = self.read(0x00, 0x60, 1) {
            snap.rf_protocol = v[0];
        }
        if let Ok(v) = self.read(0x00, 0x10, 4) {
            let raw = u32::from_le_bytes([v[0], v[1], v[2], v[3]]);
            if raw > 0 && raw < 100_000 {
                snap.fw_version = format!("V{}.{:02}", raw / 100, raw % 100);
            }
        }
        // 接收器固件版本走官方 A HUB 的 0xB0 命令，而不是配置组寄存器
        if let Ok((ver, _, _)) = self.read_fw_version(0) {
            snap.receiver_usb_version = ver;
        }
        if let Ok((ver, _, _)) = self.read_fw_version(1) {
            snap.receiver_fw_version = ver;
        }

        let status = self.fill_status(&snap);
        Ok((snap, status))
    }

    fn fill_status(&self, snap: &Snap) -> DeviceStatus {
        let mut st = DeviceStatus::default();
        let slots = snap.slot_count();
        let idx = (snap.active_index as usize).min(slots.saturating_sub(1));
        st.connection = "已连接".into();
        st.dpi_slot = idx as i32;
        if snap.dpi_table_x.len() >= idx * 2 + 2 {
            st.dpi_x = u16::from_le_bytes([snap.dpi_table_x[idx * 2], snap.dpi_table_x[idx * 2 + 1]]) as i32;
        }
        if snap.dpi_table_y.len() >= idx * 2 + 2 {
            st.dpi_y = u16::from_le_bytes([snap.dpi_table_y[idx * 2], snap.dpi_table_y[idx * 2 + 1]]) as i32;
        }
        st
    }

    pub fn switch_group(&self, group: i32) -> Result<(), String> {
        self.write(GROUP_BANK, GROUP_ADDR, &[group as u8])
    }

    /// 只读诊断：按官方 A HUB VT_nrf54L 固件通道探测接收器/鼠标版本回包。
    pub fn probe_firmware(&self) -> String {
        let mut out = String::new();
        let candidates: [(&str, [u8; 8]); 4] = [
            ("B0 00 (receiver USB)", [0x06, 0xB0, 0x00, 0, 0, 0, 0, 0]),
            ("B0 01 (receiver master)", [0x06, 0xB0, 0x01, 0, 0, 0, 0, 0]),
            ("A5 A3 00 (mouse USB)", [0x06, 0xA5, 0xA3, 0x00, 0, 0, 0, 0]),
            ("A5 B0 00 (8273 receiver)", [0x06, 0xA5, 0xB0, 0x00, 0, 0, 0, 0]),
        ];
        for (name, head) in candidates {
            let mut frame = [0u8; REPORT_BYTES];
            frame[..8].copy_from_slice(&head);
            let mut reply = String::from("无应答");
            for attempt in 0..3 {
                if self.send_frame(&frame).is_err() {
                    reply = "写入失败".into();
                    break;
                }
                for poll in 0..20 {
                    unsafe { Sleep(if poll == 0 { 20 } else { 15 }) };
                    let Some(r) = self.read_feature_report() else { continue };
                    if r[0] == 0x02 { continue; }
                    reply = format!("ACK={:02X} {}", r[0], hex(&r[..12.min(r.len())]));
                    break;
                }
                if !reply.starts_with("无应答") { break; }
                if attempt < 2 { unsafe { Sleep(40) }; }
            }
            out.push_str(&format!("{name}: {reply}\n"));
        }
        out
    }
}

fn open_first(path: &[u16], modes: &[u32]) -> Handle {
    for mode in modes {
        let h = open_device(path, *mode, 0);
        if h != INVALID_HANDLE {
            return h;
        }
    }
    INVALID_HANDLE
}

fn hex(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

/// 自检：把枚举到的全部 VID 24AE 接口与端点选择结果写成文本，用于定位「检测不到设备」
pub fn diag() -> String {
    let mut out = String::new();
    probe_write(&mut out);
    out.push_str("---- full ----\n");
    out.push_str(&diag_full());
    out
}

/// 写入通道探针：逐个 access 组合 + WriteFile/HidD_SetOutputReport 都试一遍
pub fn probe_write(out: &mut String) {
    let all = collect_all();
    let group: Vec<&Iface> = all.iter().filter(|i| i.pid == 0x1411).collect();
    let Some(ctrl) = pick_control(&group) else {
        out.push_str("probe: no control iface\n");
        return;
    };
    let mut frame = [0u8; REPORT_BYTES];
    frame[0] = REPORT_ID_CONTROL;
    frame[1] = FRAME_TAG;
    frame[2] = CMD_UNLOCK;
    for (name, access) in [
        ("RW", GENERIC_READ | GENERIC_WRITE),
        ("W", GENERIC_WRITE),
        ("R", GENERIC_READ),
        ("0", 0),
    ] {
        let h = open_device(&ctrl.path, access, 0);
        if h == INVALID_HANDLE {
            out.push_str(&format!("probe[{}]: open fail {}\n", name, unsafe { GetLastError() }));
            continue;
        }
        let mut written = 0u32;
        let ok = unsafe {
            WriteFile(
                h,
                frame.as_ptr(),
                REPORT_BYTES as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        out.push_str(&format!(
            "probe[{}]: WriteFile ok={} written={} err={}\n",
            name,
            ok,
            written,
            unsafe { GetLastError() }
        ));
        let set_ok = unsafe { HidD_SetOutputReport(h, frame.as_ptr(), REPORT_BYTES as u32) };
        out.push_str(&format!(
            "probe[{}]: SetOutputReport ok={} err={}\n",
            name,
            set_ok,
            unsafe { GetLastError() }
        ));
        unsafe { CloseHandle(h) };
    }
}

pub fn diag_full() -> String {
    let mut out = String::new();
    let setupapi_count = enumerate().len();
    let all = collect_all();
    out.push_str(&format!(
        "interfaces(VID 24AE) = {} (setupapi={} merged={})\n",
        all.len(),
        setupapi_count,
        all.len()
    ));
    for i in &all {
        out.push_str(&format!(
            "  pid={:04X} up={:04X} usage={:04X} in={} out={} feat={} r={} w={} path={}\n",
            i.pid,
            i.usage_page,
            i.usage,
            i.in_len,
            i.out_len,
            i.feat_len,
            i.read_ok,
            i.write_ok,
            String::from_utf16_lossy(&i.path)
        ));
    }
    let group: Vec<&Iface> = all.iter().filter(|i| i.pid == 0x1411).collect();
    out.push_str(&format!("group(1411) = {}\n", group.len()));
    for g in &group {
        out.push_str(&format!(
            "  G pid={:04X} up={:04X} usage={:04X} feat={} out={} in={} r={} w={}\n",
            g.pid, g.usage_page, g.usage, g.feat_len, g.out_len, g.in_len, g.read_ok, g.write_ok
        ));
    }
    out.push_str(&format!(
        "pick_control = {:?}\n",
        pick_control(&group).map(|i| i.usage)
    ));
    out.push_str(&format!(
        "pick_feature = {:?}\n",
        pick_feature(&group).map(|i| i.usage)
    ));
    out.push_str(&format!(
        "pick_status  = {:?}\n",
        pick_status(&group).map(|i| i.usage)
    ));
    out.push_str(&format!(
        "status_path  = {:?}\n",
        pick_status(&group).map(|i| String::from_utf16_lossy(&i.path))
    ));
    match Hid::open() {
        Ok(dev) => {
            out.push_str(&format!("open OK pid={:04X}\n", dev.pid));
            match dev.snapshot() {
                Ok((snap, st)) => out.push_str(&format!(
                    "snapshot OK group={} bank={:02X} fw={} dpi={}/{} slots={}\n",
                    snap.active_group, snap.bank, snap.fw_version, st.dpi_x, st.dpi_y, snap.slot_count()
                )),
                Err(e) => out.push_str(&format!("snapshot ERR {}\n", e)),
            }
        }
        Err(e) => out.push_str(&format!("open ERR {}\n", e)),
    }
    out
}

// ---------------------------------------------------------------- 状态广播线程
/// 状态广播是事件驱动输入报告（0x07，19 字节），用 overlapped ReadFile 长期挂着。
/// 电池、连接方式、当前档位全部来自这里；读不到就保持默认值，不影响配置读写。
pub fn spawn_status_reader(
    path: Vec<u16>,
    out: Arc<Mutex<DeviceStatus>>,
    alive: Arc<AtomicBool>,
    repaint: impl Fn() + Send + 'static,
) {
    // 休眠唤醒后的鼠标不会主动广播 0x07，留一份控制端点路径用于周期性发解锁帧。
    let ctrl_path = collect_all()
        .iter()
        .find(|i| i.pid == 0x1411 && i.usage_page == 0xFF00 && i.usage == 0x000E)
        .map(|i| i.path.clone());
    std::thread::spawn(move || {
        unsafe {
            let event = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
            let mut buf = [0u8; 64];
            let mut ticks = 0u32;
            let t0 = std::time::Instant::now();
            // 最近一次从 0x07 广播或 Feature 0x08 查询拿到有效电量的时刻。
            // 广播慢/丢失时，用只读 Feature 查询兜底刷新，保证电量显示实时。
            let mut last_status = std::time::Instant::now();
            let apply_status = |out: &Arc<Mutex<DeviceStatus>>,
                                rep: &[u8],
                                forced: bool,
                                last_status: &mut std::time::Instant,
                                slog: &dyn Fn(String),
                                repaint: &dyn Fn()|
             -> bool {
                if rep.len() < 10 || rep[0] != REPORT_ID_STATUS {
                    return false;
                }
                let Some(st) = parse_status(rep) else { return false };
                if st.battery < 0 && !forced {
                    return false;
                }
                *last_status = std::time::Instant::now();
                let mut changed = false;
                let mut saved: Option<(i32, bool, String)> = None;
                if let Ok(mut guard) = out.lock() {
                    if st.battery >= 0 {
                        if guard.battery != st.battery || guard.charging != st.charging {
                            changed = true;
                        }
                        guard.battery = st.battery;
                        guard.charging = st.charging;
                        saved = Some((guard.battery, guard.charging, guard.connection.clone()));
                    }
                    if st.connection != "未知链路" && guard.connection != st.connection {
                        guard.connection = st.connection.clone();
                        changed = true;
                        if let Some((b, c, _)) = saved.take() {
                            saved = Some((b, c, guard.connection.clone()));
                        }
                    }
                    if st.dpi_slot > 0 && guard.dpi_slot != st.dpi_slot {
                        guard.dpi_slot = st.dpi_slot;
                        changed = true;
                    }
                    if st.dpi_x > 0 { guard.dpi_x = st.dpi_x; }
                    if st.dpi_y > 0 { guard.dpi_y = st.dpi_y; }
                }
                if let Some((b, c, conn)) = saved {
                    crate::link::save_cached_status(b, c, &conn);
                }
                if changed {
                    repaint();
                }
                slog(format!("status battery={} charging={} link={}", st.battery, st.charging, st.connection));
                true
            };
            let log_path = std::env::var_os("VT3S_HUB_STATUS_LOG");
            let slog = |line: String| {
                if let Some(p) = log_path.as_ref() {
                    use std::io::Write;
                    if let Ok(mut f) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(p)
                    {
                        let _ = writeln!(f, "{line}");
                    }
                }
            };
            // 只读 Feature 0x08 查询：不写解锁帧，不会打断 0x07 广播。
            // 设备若把状态放在 GET_REPORT 应答里，首帧电量可以做到 0 秒上屏。
            if let Some(rep) = feature_probe(&ctrl_path, 0x08) {
                let hex: String = rep[..20]
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                slog(format!("feat08 {hex}"));
                apply_status(&out, &rep, true, &mut last_status, &slog, &repaint);
            }
            // 状态端点打开失败或句柄失效时重连；1.2s 短超时 CancelIoEx 会把约 3 秒
            // 一帧的 0x07 状态包全丢掉，所以让同一个 IRP 长期挂着，每 300ms 检查退出标志。
            // 顺序很关键：必须先把读 IRP 挂上去再发唤醒帧，否则设备立即回的那一包没人接，
            // 界面就会停在「电量 —」直到下一个 3 秒广播周期。
            while alive.load(Ordering::Relaxed) {
                let mut handle = open_device(&path, GENERIC_READ, FILE_FLAG_OVERLAPPED);
                if handle == INVALID_HANDLE {
                    handle = open_device(&path, GENERIC_READ | GENERIC_WRITE, FILE_FLAG_OVERLAPPED);
                }
                if handle == INVALID_HANDLE {
                    wake_ctrl(&ctrl_path);
                    slog("open fail".to_string());
                    Sleep(400);
                    continue;
                }
                while alive.load(Ordering::Relaxed) {
                    let mut ov = Overlapped {
                        internal: 0,
                        internal_high: 0,
                        offset: 0,
                        offset_high: 0,
                        h_event: event,
                    };
                    let mut read = 0u32;
                    ResetEvent(event);
                    ticks += 1;
                    let ok = ReadFile(handle, buf.as_mut_ptr(), 64, &mut read, &mut ov);
                    let mut got = ok != 0;
                    if ok == 0 && GetLastError() == ERROR_IO_PENDING {
                        slog(format!("arm tick={ticks}"));
                        // IRP 已挂起，现在发解锁帧 + Feature 0x08 查询，冷启动时设备会
                        // 立刻回一帧 0x07；首包未到之前每 300ms 补一针，到点后每 3 秒一针。
                        let mut waited = 0u32;
                        loop {
                            if !alive.load(Ordering::Relaxed) {
                                CancelIoEx(handle, &ov);
                                GetOverlappedResult(handle, &ov, &mut read, 1);
                                got = false;
                                break;
                            }
                            if WaitForSingleObject(event, 300) == WAIT_OBJECT_0 {
                                let mut transferred = 0u32;
                                if GetOverlappedResult(handle, &ov, &mut transferred, 0) != 0 {
                                    read = transferred;
                                    got = true;
                                }
                                break;
                            }
                            waited += 1;
                            // 广播超过 700ms 没来时，补一针只读 Feature 0x08 查询：
                            // 绝不写 06 A5 A3 解锁帧（实测会抑制 0x07 广播），
                            // 但能从特征端点立刻拿到最新电量，UI 不再卡在「读取中」或旧百分比。
                            if last_status.elapsed().as_millis() >= 700 {
                                if let Some(rep) = feature_probe(&ctrl_path, 0x08) {
                                    apply_status(&out, &rep, false, &mut last_status, &slog, &repaint);
                                }
                            }
                            // 关键：状态链路绝不主动写解锁帧。实测每写一次 06 A5 A3，
                            // 设备就把 0x07 广播往后拖甚至彻底停掉（1.4s → 5.6s → 12.8s），
                            // 界面就卡在「读取中」。10 秒收不到包只重开句柄，不发任何帧。
                            if waited >= 33 {
                                slog("stale reopen".to_string());
                                break;
                            }
                        }
                    }
                    if got && read as usize >= 9 && buf[0] == REPORT_ID_STATUS {
                        slog(format!(
                            "pkt {} battery={} t={}ms",
                            read,
                            if read as usize > 8 { buf[8] } else { 0 },
                            t0.elapsed().as_millis()
                        ));
                        apply_status(&out, &buf[..read as usize], false, &mut last_status, &slog, &repaint);
                    }
                }
                CancelIoEx(handle, std::ptr::null());
                CloseHandle(handle);
            }
            CloseHandle(event);
        }
    });
}

fn wake_ctrl(path: &Option<Vec<u16>>) -> (bool, u32) {
    let Some(path) = path.as_ref() else { return (false, 0) };
    unsafe {
        let ch = open_device(path, GENERIC_READ | GENERIC_WRITE, 0);
        if ch == INVALID_HANDLE {
            return (false, 0);
        }
        let mut frame = [0u8; REPORT_BYTES];
        frame[0] = REPORT_ID_CONTROL;
        frame[1] = FRAME_TAG;
        frame[2] = CMD_UNLOCK;
        let mut written = 0u32;
        WriteFile(
            ch,
            frame.as_ptr(),
            REPORT_BYTES as u32,
            &mut written,
            std::ptr::null_mut(),
        );
        // 解锁帧只是打开广播；再发一次 Feature 0x08 状态查询，设备会立刻回 0x07，
        // 这样开机第一帧不用等 3 秒周期。
        let mut feat = [0u8; REPORT_BYTES];
        feat[0] = 0x08;
        HidD_GetFeature(ch, feat.as_mut_ptr(), REPORT_BYTES as u32);
        // A HUB 同时占用时 CreateFile 可能拿到句柄但 WriteFile 失败，换只写权限再试一次
        if written != REPORT_BYTES as u32 {
            CloseHandle(ch);
            let ch = open_device(path, GENERIC_WRITE, 0);
            if ch != INVALID_HANDLE {
                WriteFile(
                    ch,
                    frame.as_ptr(),
                    REPORT_BYTES as u32,
                    &mut written,
                    std::ptr::null_mut(),
                );
                HidD_GetFeature(ch, feat.as_mut_ptr(), REPORT_BYTES as u32);
                CloseHandle(ch);
            }
        } else {
            CloseHandle(ch);
        }
        (true, written)
    }
}

/// 只读一次 Feature 报告，不写任何控制帧。
fn feature_probe(path: &Option<Vec<u16>>, report_id: u8) -> Option<[u8; REPORT_BYTES]> {
    let path = path.as_ref()?;
    unsafe {
        let ch = open_device(path, GENERIC_READ | GENERIC_WRITE, 0);
        if ch == INVALID_HANDLE {
            return None;
        }
        let mut buf = [0u8; REPORT_BYTES];
        buf[0] = report_id;
        let ok = HidD_GetFeature(ch, buf.as_mut_ptr(), REPORT_BYTES as u32);
        CloseHandle(ch);
        if ok == 0 {
            None
        } else {
            Some(buf)
        }
    }
}

fn parse_status(data: &[u8]) -> Option<DeviceStatus> {
    if data.len() < 10 || data[0] != REPORT_ID_STATUS {
        return None;
    }
    let marker = data[1] & 0xFD;
    let kind = marker & 0xF0;
    let connection = match kind {
        0x20 => "2.4G 接收器",
        0x10 => "USB 有线",
        _ => "未知链路",
    };
    let slot = (data[2] & 0x0F) as i32;
    let dpi_x = data[3] as i32 | ((data[4] as i32) << 8);
    let dpi_y = data[5] as i32 | ((data[6] as i32) << 8);
    let battery = data[8] as i32;
    let charging = (data[7] & 0x02) != 0 || data[9] == 0x01 || data[9] == 0x02;
    if dpi_x == 0 && dpi_y == 0 && battery == 0 {
        return None;
    }
    Some(DeviceStatus {
        connection: connection.to_string(),
        dpi_slot: if slot <= 6 { slot } else { 0 },
        dpi_x: if (50..=26000).contains(&dpi_x) { dpi_x } else { 0 },
        dpi_y: if (50..=26000).contains(&dpi_y) { dpi_y } else { 0 },
        battery: if battery <= 100 { battery } else { -1 },
        charging,
    })
}


