# VT3S HUB

雷柏 **VT3S**（VID `24AE` / PID `1411`）的第三方配置台，用 Rust + egui 重写。
单文件 exe、无内核驱动、无注入、无第三方运行时（不需要 .NET / VCRedist / WebView2）。

当前版本：**v1.0.30**（[下载安装包](https://github.com/nircikt/vt3s-hub/releases/latest)；发布说明见 [docs/release-notes-v1.0.30.md](docs/release-notes-v1.0.30.md)）。

启动后自动检查 GitHub Releases；发现新版本会在顶部弹出更新横幅，一键下载并静默覆盖安装旧版本，安装后自动重启。

固件页会读取鼠标固件、接收器 USB 固件与接收器透传/主控固件，并在官方驱动有更新时提供「下载更新」入口。

> 官方 A HUB 能做的都做，另外补了官方界面里没有的东西：**按键扫描率**（官方 UI 不暴露但固件真实可读写）。

![概览](docs/screenshots/overview.png)

## 安装

提供两种分发方式：

- **安装包**：[VT3S-HUB-1.0.30-Setup.exe](https://github.com/nircikt/vt3s-hub/releases/download/v1.0.30/VT3S-HUB-1.0.30-Setup.exe)（Inno Setup，简体中文 / English）——安装目录可选（默认优先 `D:\VT3S HUB`，无 D 盘时为 `%LOCALAPPDATA%\Programs\VT3S HUB`），可自由改到 C 盘或 D 盘；可选创建桌面快捷方式，安装结束可直接启动。
- **便携 exe**：`target\release\vt3s-hub.exe`（约 3.8 MB 单文件）——解压即用，不需要安装；也可用 `installer\install-local.ps1` 安装到指定目录并创建快捷方式。

## 功能

| 页面 | 内容 |
|---|---|
| 概览 | 电量环形图、连接方式、当前档位 DPI、回报率、按键扫描率、四组预设方案 |
| DPI 设置 | 官方 A HUB 同款交互：档位胶囊 + 色带滑杆（400–6400 刻度）+ 数值气泡 + `‹ ›` 步进器 + 横向/纵向独立开关，最多 7 档 |
| 改键 | 左/中/右/侧键/DPI 键重映射、宏录制、组合键（Ctrl/Shift/Alt/Win） |
| 性能 | 回报率 125–8000Hz、**按键扫描率 1000/2000/4000/8000Hz**、按键防抖（按下去抖 / 抬起去抖同页两个页签，0–32ms 刻度）、性能块只读展示 |
| 参数 | Windows 指针速度 1–20、关闭指针加速、静默高度 LOD、玻璃模式、运动同步、传感器角度、休眠、低电、射频 |
| 鼠标设置 | 无线休眠、低电阈值、无线/有线模式、配对与出厂重置说明 |
| 固件 | 鼠标固件 `V1.45`、接收器 USB `V0.41`、接收器透传/主控 `V2.06`（官方 `06 B0 00/01` 只读命令），官方驱动有更新时显示「下载更新」，刷写说明（本期不提供刷写入口） |
| 关于 | 构建信息、协议要点、安全边界、自动更新状态与手动检查入口 |

## 构建

```powershell
# 需要 Rust 1.75+ 与 MSVC 工具链（rustup default stable-x86_64-pc-windows-msvc）
cargo build --release
# 产物：target\release\vt3s-hub.exe（约 3.6 MB，单文件）
```

`Cargo.toml` 已配置 `lto = "fat"`、`codegen-units = 1`、`panic = "abort"`、`strip = true`、`opt-level = 3`。

### 自检参数

```powershell
vt3s-hub.exe --diag hid-diag.txt          # 枚举 VID 24AE 的全部 HID 子接口并试开通道
vt3s-hub.exe --page 3 --wait 10 --shot out.ppm   # 打开第 4 页，10 秒后截图并退出（调试 UI 用）
```

## 协议（真机验证）

```
控制端点 0xFF00 / 0x000E · 输出 33B · rid 0x06
特征端点 0xFF00 / 0x000F · 特征 33B · rid 0x08
状态端点 0xFF00 / 0x0002 · 输入 19B · rid 0x07（事件驱动，电量/连接/档位）

读   06 A5 A4 len addr bank
写   06 A5 A5 len addr bank 00 00 data…
解锁 06 A5 A3 00 00
应答 ACK 01 成功 / 02 忙 / 00 非法，数据在 [4..]
bank = 0x08 + 4 × group，组指针 0x01:0x0C
```

| 寄存器 | 含义 |
|---|---|
| `0x88` / `0xC8` | DPI 表 X / Y |
| `0x96` / `0x98` | 档位数 − 1 / 当前档 |
| `0x80` | 回报率（125→08 250→04 500→02 1000→01 2000→84 4000→82 8000→81） |
| `0x81` | 按键扫描率（3..6 → 1000/2000/4000/8000Hz） |
| `0x84` | 静默高度 LOD（1..11 → (code+9)/10 mm） |
| `0x85` | 运动同步 |
| `0xC0` / `0xC1` / `0xC2` | 按键防抖 / 抬起延迟 / 休眠（255 = 永不） |
| `0xC3` / `0xC4` / `0xC5` | 修正位（bit=1 关）/ 角度（i8）/ 玻璃模式 |
| `0xD8` / `0xD9` / `0xDC` | 射频 / 低电 / 性能块 7B |
| `0x00:0x60` | 通讯协议；`0x00:0x10` 固件版本（u32/100 → `V1.45`） |
| `06 B0 00/01` | 接收器 USB / 透传固件版本（4 字节小端，Feature 0x08 应答） |

完整记录见 [docs/protocol.md](docs/protocol.md)。

## 稳健性

官方 A HUB 同时运行时，SetupAPI 有时只吐出部分子接口（`col01..col04`），会误报「未检测到设备」。
本程序在枚举缺端点时按父实例路径反推 `col` 与实例号逐个试探补齐（`src/hid.rs::synthesize_siblings`），
再挑控制/特征/状态端点，因此与官方软件共存时也能连上。

## 安全边界

不加载内核驱动、不签名、不注入任何进程、不挂钩输入、不读游戏内存、不做全局热键拦截。
所有写入都是板载配置寄存器，写完立刻回读校验，任一项不一致立即停止并报出具体 `bank/addr`。
唯一改到系统的操作是「Windows 指针速度」与「关闭指针加速」，走 `SystemParametersInfo`，随改随撤。

## 许可

MIT，见 [LICENSE](LICENSE)。
