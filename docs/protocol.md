# 雷柏 VT3S / A HUB HID 协议规格（Rust 可照抄版）

> 读者：直接照着写 Rust 的人。所有 opcode / 字节都标注了出处，找不到证据的写 `UNKNOWN` 并说明缺什么。
>
> 证据来源（全部本地、只读，未联网）：
> - `vt3s-upload/native/src/hid.cpp`（协议与端点，1023 行）
> - `vt3s-upload/native/src/config.cpp`（码表、校验、写序列）
> - `vt3s-upload/native/src/common.h`（常量、数据模型）
> - `vt3s-upload/native/src/ahub_pages.inc`、`ui_v2.cpp`（A HUB 同款 UI 的字段语义）
> - `vt3s-upload/native/src/virtual_offset_core.h`（虚拟偏移内核）
> - `ahub_hid_protocol.md`（早期 bank dump 与型号伪装实测）
> - `re/firmware-report.md`（版本寄存器、ACK 语义、65 字节路径实测）
>
> 约定：`文件:行` 相对 `work\`；`U` = UNKNOWN；`AB` = 当前配置组 bank = `0x08 + 4*group`。

---

## 0. 一页速查

| 项 | 值 | 出处 |
|---|---|---|
| VID | `0x24AE` | `common.h:20` |
| 正常 PID | `0x1411`（VT3S 2.4G，实测） | `hid.cpp:557-558` |
| bootloader PID | `0x4611` | `hid.cpp:558`、`re/firmware-report.md:19,101-103` |
| 控制端点 | UsagePage `0xFF00` / Usage `0x000E`，输出报告 33B，报告 ID `0x06` | `hid.cpp:7-12,469-491` |
| 应答端点 | UsagePage `0xFF00` / Usage `0x000F`，特征报告 33B，报告 ID `0x08` | `hid.cpp:10-11,493-504` |
| 状态端点 | UsagePage `0xFF00` / Usage `0x0002`，输入报告 19B，报告 ID `0x07` | `hid.cpp:11-12,506-520` |
| 请求帧 | `06 A5 <cmd> <len> <addr> <bank> 00 00 <data…>` | `hid.cpp:22-25,702-710,762-771` |
| 响应帧 | `HidD_GetFeature` 取 33B，`[0]=ACK`，数据从 `[4]` 起 | `hid.cpp:13-14,65,725-738` |
| cmd | `0xA3` 解锁 / `0xA4` 读 / `0xA5` 写 | `hid.cpp:60-62` |
| 写流程 | 解锁 → 30ms → 写 → 30ms → 回读比对（≤3 次） | `hid.cpp:67-72,759-788` |
| 读流程 | 发一次 → 20ms 后轮询、之后每 10ms，≤12 次（忙 `0x02` 继续等） | `hid.cpp:69-71,717-741` |
| 单帧数据上限 | 25 字节（33 − 8 字节头） | `hid.cpp:58` |

---

## 1. 设备发现

### 1.1 VID / PID 表

| 角色 | VID | PID | 说明 | 出处 |
|---|---|---|---|---|
| 厂商（全部型号共用） | `0x24AE` | — | 枚举时只按 VID 过滤，再按 PID 分组 | `common.h:20`、`hid.cpp:416,436` |
| VT3S 2.4G（实测在用） | `0x24AE` | `0x1411` | 首选；本机真机 PID | `hid.cpp:557-558` |
| 同族候选 | `0x24AE` | `0x1410` | 排第二，未实测 | `hid.cpp:558` |
| 同族候选 | `0x24AE` | `0x1406` | 排第三，未实测 | `hid.cpp:558` |
| 同族候选（8K 无线） | `0x24AE` | `0x4606` | 排第四，未实测 | `hid.cpp:558` |
| bootloader / 8K 变体 | `0x24AE` | `0x4611` | 排最后；进 bootloader 后设备以此 PID 重新枚举 | `hid.cpp:558`、`re/firmware-report.md:19` |
| 变体正常态 | `0x24AE` | `0x1412` | DLL 设备表里出现，本机未枚举到 | `re/firmware-report.md:101-102` |
| 变体 bootloader | `0x24AE` | `0x4612` | `0x1412` 对应的 bootloader PID | 同上 |
| 变体正常态 | `0x24AE` | `0x1422` | DLL 设备表里出现，本机未枚举到 | `re/firmware-report.md:103` |
| 变体 bootloader | `0x24AE` | `0x4622` | `0x1422` 对应的 bootloader PID | 同上 |

**坑（重要）**：设备在 `bank 0x00 / addr 0x00` 自报的信息块里，偏移 `+0x04` 恒为 `11 46`（= `0x4611`），即使正常模式下枚举出来的 PID 是 `0x1411`。所以**绝不能**用 `bank 00:04` 当作 PID 判据，只能信 HID 属性 / 设备路径。

```
bank=00 addr=00 len=14 data.AE.24.00.00.11.46.00.00.5A.00.00.00.DE.C2
                                     ^^^^^ ^^^^^ 自报 0x4611（bootloader 身份）
```
出处：`re/firmware-report.md:85,91-92`、`ahub_hid_protocol.md:82-92`。

### 1.2 需要打开的接口（配置 vs 数据）

一台鼠标在 Windows 上暴露成**多个 HID 接口实例**，路径里的 `mi_0x` 各不相同，必须按「用法页 + 用途 + 报告长度」选，不要硬编码 mi 编号（`hid.cpp:18-20`）。

| 用途 | 典型路径片段 | UsagePage | Usage | 报告类型 | 长度 | 访问方式 | 出处 |
|---|---|---|---|---|---|---|---|
| 命令控制（配置写入口） | `mi_01&col05` | `0xFF00` | `0x000E` | Output | 33 | `GENERIC_READ\|GENERIC_WRITE`，同步 | `hid.cpp:7-10,469-491,583-585` |
| 命令应答（配置读出口） | `mi_01&col06` | `0xFF00` | `0x000F` | Feature | 33 | `GENERIC_READ`（源码用 R\|W） | `hid.cpp:10-11,493-504,586-588` |
| 状态广播（数据面，可选） | `mi_01&col09` | `0xFF00` | `0x0002` | Input | 19 | `GENERIC_READ` + `FILE_FLAG_OVERLAPPED` | `hid.cpp:11-12,506-520,613-622` |
| 系统标准鼠标 | `mi_00` | 标准鼠标页 | — | Input 8 / Output 0 | 8 / 0 | 不可用于 33B 命令 | `hid.cpp:7-8` |
| 厂商鼠标/固件接口 | `mi_02` | `0xFF00`（回退判据 `0x0001`） | U | Input | 513（实测） | 只探测存在，打开即关 | `hid.cpp:12,522-532,603-610` |

端点选择优先级（`hid.cpp:469-520`）：

1. 控制：`0xFF00/0x000E` 且 `OutputReportByteLength >= 33` → 退化到「任意 `0xFF00` 且 ≥33」→ 再退化到「路径含 `mi_01` 或 `mi_00` 且 ≥33」。
2. 应答：`0xFF00/0x000F` 且 `FeatureReportByteLength >= 33` → 退化到「任意特征报告 ≥33」。
3. 状态：`0xFF00/0x0002` 且 `InputReportByteLength >= 19` → 退化到「`0xFF00` 且 19..64」。

### 1.3 设备路径匹配串

Windows 上的实际形态（`hid.cpp:159` 的注释，VID 由 `common.h:20` 代入）：

```
\\?\hid#vid_24ae&pid_1411&mi_01&col05#8&2f86b304&0&0004#{4d1e55b2-f16f-11cf-88cb-001111000030}
```

| 做法 | 规则 | 出处 |
|---|---|---|
| 先小写化再找 | `vid_` 后取 4 个 hex，再在其后找 `pid_` 取 4 个 hex | `hid.cpp:160-167` |
| 正则（推荐） | `(?i)vid_([0-9a-f]{4})&pid_([0-9a-f]{4})` | 同上 |
| 简易选择串（脚本实现） | `VID_24AE&PID_1411&MI_01` + `Col05` / `Col06` | `hid_rw.ps1:46-47` |
| 接口类 GUID | `{4D1E55B2-F16F-11CF-88CB-001111000030}` | `hid.cpp:75-77` |

注意：设备路径大小写不固定（同一串在源码注释里出现过小写 `hid#vid_24ae` 与全大写 `hid#VID_24AE` 两种写法），**必须先转小写**再比对，否则会漏设备（`hid.cpp:80-90,160-167`）。

### 1.4 CreateFileW 参数

| 参数 | 控制/应答句柄 | 状态句柄 | 出处 |
|---|---|---|---|
| `dwDesiredAccess` | `GENERIC_READ\|GENERIC_WRITE`（读失败退 `GENERIC_WRITE`，写失败退 `GENERIC_READ`） | `GENERIC_READ`（失败退 R\|W） | `hid.cpp:583-588,614-619` |
| `dwShareMode` | `FILE_SHARE_READ\|FILE_SHARE_WRITE`（= `0x3`） | 同左 | `hid.cpp:170-171` |
| `lpSecurityAttributes` | `NULL` | `NULL` | `hid.cpp:170` |
| `dwCreationDisposition` | `OPEN_EXISTING` | `OPEN_EXISTING` | `hid.cpp:171` |
| `dwFlagsAndAttributes` | `0`（同步） | `FILE_FLAG_OVERLAPPED` | `hid.cpp:585-588,614-615` |
| `hTemplateFile` | `NULL` | `NULL` | `hid.cpp:171` |

要点：

- 共享模式必须是 `READ|WRITE`，否则 A HUB 同时开着的时候打不开；代价是两个进程会抢同一条 33B 通道，表现为 ACK `0x02`（`re/firmware-report.md:289-292`）。
- 枚举阶段探测句柄的顺序是 `R|W` → `R` → `W`（`hid.cpp:418-431`）。**但只用 `GENERIC_WRITE` 打开的句柄，`HidD_GetPreparsedData` 会失败**，拿到的 caps 全是 0，端点就选不出来 —— 枚举时至少要给 `GENERIC_READ`。

### 1.5 报告长度：33 vs 65

| 长度 | 用途 | 本机结论 | 出处 |
|---|---|---|---|
| 33（`0x21`） | 控制输出报 `0x06` / 特征应答报 `0x08` | **唯一可用**；所有读写都走 33B | `hid.cpp:57,662-665` |
| 19（`0x13`） | 状态输入报 `0x07` | 可用，事件驱动/约 3 秒心跳 | `hid.cpp:16-17,73,196` |
| 65（`0x41`） | A HUB DLL 里的 `hid_get_feature_report(dev, buf, 0x41)` 信息块 | **本机不可用**：`feat.exe 6 65` → rid 0/1 = `err 87`（`ERROR_INVALID_PARAMETER`），rid 8 = `err 31`；`feat.exe 6 33` → rid 8 正常 | `re/firmware-report.md:62-72` |

结论：VT3S 只暴露 33 字节特征报告 + 33 字节输出报告，**不要照抄 DLL 的 65 字节路径**。

### 1.6 打开顺序（伪代码）

```
for pid in [0x1411, 0x1410, 0x1406, 0x4606, 0x4611, <枚举到的其它 PID>]:   # hid.cpp:557-564
    group = 该 PID 的所有接口
    ctrl  = pick_control(group)      # 0xFF00/0x000E/out>=33
    feat  = pick_feature(group)      # 0xFF00/0x000F/feat>=33
    if ctrl == null or feat == null: continue
    ctrl_h = CreateFileW(ctrl.path, R|W, SHARE_R|W, OPEN_EXISTING, 0)
    feat_h = CreateFileW(feat.path, R|W, SHARE_R|W, OPEN_EXISTING, 0)
    if 任一失败: continue
    group_idx = read(bank=0x01, addr=0x0C, len=1)   # 失败按 1 处理
    AB = 0x08 + 4*group_idx
    status_h = CreateFileW(status.path, R, SHARE_R|W, OPEN_EXISTING, FILE_FLAG_OVERLAPPED)
    return 成功
```

出处：`hid.cpp:540-644`（其中 `624-631` 是组号探测，`633` 是挂状态读）。

---

## 2. 报文框架

### 2.1 请求帧（33 字节，全部由主机 `WriteFile` 到控制句柄）

| 偏移 | 值 | 含义 | 出处 |
|---|---|---|---|
| `[0]` | `0x06` | 报文 ID（Output Report ID） | `hid.cpp:54,703,763` |
| `[1]` | `0xA5` | 帧固定标记 `kFrameTag` | `hid.cpp:59,704,764` |
| `[2]` | cmd | `0xA3` 解锁 / `0xA4` 读 / `0xA5` 写 | `hid.cpp:60-62,705,765` |
| `[3]` | len | 数据长度，`1..25`；解锁时写 `0` | `hid.cpp:58,706,766` |
| `[4]` | addr | 寄存器地址 | `hid.cpp:707,767` |
| `[5]` | bank | bank 号；`AB` 或 `0x00`/`0x01` | `hid.cpp:708,768` |
| `[6]` | `0x00` | 保留（源码不写，保持 0） | `hid.cpp:702`（`frame{}` 零初始化） |
| `[7]` | `0x00` | 保留 | 同上 |
| `[8..8+len-1]` | data | 写命令的数据；读命令不填 | `hid.cpp:769-771` |
| `[8+len..32]` | `0x00` | 补零 | `hid.cpp:702` |

三种命令的实际帧：

```
解锁  : 06 A5 A3 00 00 00 00 00 …（[3] 起全 0，共 33 字节）      hid.cpp:673-676
读    : 06 A5 A4 <len> <addr> <bank> 00 00 00 …                  hid.cpp:702-708
写    : 06 A5 A5 <len> <addr> <bank> 00 00 <data…> 00 …          hid.cpp:762-771
```

### 2.2 响应帧（33 字节，由主机 `HidD_GetFeature` 从特征句柄取）

| 偏移 | 含义 | 出处 |
|---|---|---|
| `[0]` | ACK：`0x01` 成功 / `0x02` 忙 / `0x00` 非法 bank-addr | `hid.cpp:725-731`、`re/firmware-report.md:236-242` |
| `[1..3]` | **U**（源码不解析）。唯一观测：解锁应答形如 `01 91 …`，`[1]=0x91` 的含义未确认 | `hid.cpp:26` |
| `[4..4+len-1]` | 读到的数据 | `hid.cpp:65,736-738` |
| 其余 | 未定义/补零 | — |

**最容易写错的地方**：请求的数据从 `[8]` 开始，响应的数据从 `[4]` 开始。两个偏移不一样，别用一个常量。`hid.cpp:65` 专门定义了 `kFeatureDataOffset = 4`。

`HidD_GetFeature` 的调用约定（实测）：调用前把 `buf[0]` 设成 `0x08`，返回后 `buf[0]` 已被设备数据覆盖成 ACK，所以按「无报文 ID 布局」解析（`hid.cpp:13-14,661-666`）。这是 Windows 侧行为，Linux hidraw 是 `[5]` 起。

### 2.3 长度 / 校验 / 序号规则

| 规则 | 结论 | 出处 |
|---|---|---|
| 长度 | 只有 `[3]` 一个字节；合法 `1..25`；`0` 或 `>25` 直接被本地拒绝 | `hid.cpp:695-698,753-756` |
| 校验和 | **没有**。帧内无 CRC/checksum 字段，设备靠 ACK 表态 | `hid.cpp:702-708`（帧全零填充，无校验位） |
| 序号 | **没有**。无 seq/tag 字段，应答不带请求 ID | 同上 |
| 分片 | **没有**。一帧装不下就装不下，源码无续传/偏移拼接逻辑 | `hid.cpp:58,689-745` |
| 应答匹配 | 靠「同一时刻只有一条在途命令」+ ACK 状态机，不靠 ID | `hid.cpp:717-739` |
| 写成功判据 | 不看 ACK，看**回读比对** | `hid.cpp:782-786` |

因为无序号，**并发是致命的**：两个读者同时发命令 → 双方都只看到 `0x02`，永远超时（实测见 `re/firmware-report.md:289-292`）。Rust 侧务必用一把互斥锁把「命令 + 取应答」整体串起来。

### 2.4 超时与重试（毫秒）

| 常量 | 值 | 含义 | 出处 |
|---|---|---|---|
| `kUnlockSettleMs` | 30 | 解锁后必须等，否则紧随的写被忽略 | `hid.cpp:67,685` |
| `kWriteSettleMs` | 30 | 写完等到能回读 | `hid.cpp:68,780` |
| `kReadSettleMs` | 20 | 读命令发出后第一次取应答前的等待 | `hid.cpp:69,720` |
| 轮询间隔 | 10 | 第 2 次起每次取应答前等待 | `hid.cpp:720` |
| `kReadPolls` | 12 | 单条命令内最多取 12 次应答（`0x02` 继续） | `hid.cpp:71,719` |
| 读命令重发 | 4 | `kReadCommandTries`，每次之间 `Sleep(30)` | `hid.cpp:70,701,740` |
| 写重试 | 3 | `kWriteAttempts`，每次之间 `Sleep(20)` | `hid.cpp:72,759,787` |
| 状态读超时 | 50 | `CancelIoEx` 后等事件的上限 | `hid.cpp:291` |

按常量推算的**最坏耗时**（派生值，不是实测）：

- 单次读：`20 + 11×10 = 130ms`；整条读命令 4 次重发：`4×(130+30) = 640ms`。
- 单次写：`30(解锁) + 30(settle) + ≤130(回读) + 20 = ≈210ms`；3 次：`≈630ms`。

### 2.5 ACK 三个值

| ACK | 含义 | 主机动作 | 出处 |
|---|---|---|---|
| `0x01` | 成功，`[4..]` 是数据 | 取数据/判成功 | `hid.cpp:727-738` |
| `0x02` | 设备忙（另一进程在驱动，或上一条还没处理完） | **不要重发命令**，继续轮询；`kReadPolls` 用完才算超时 | `hid.cpp:717-726` |
| `0x00` | 非法 bank/addr（该型号没实现这段地址空间） | 立即失败，报「不支持」，不要当超时重试 | `hid.cpp:727-731`、`re/firmware-report.md:242,274-276` |

其它值（如 `0x03+`）源码一律按异常处理并中止（`hid.cpp:727-731`）。是否还有别的语义：**U**。

### 2.6 状态广播（数据面，19 字节输入报 `0x07`）

| 偏移 | 含义 | 换算 | 出处 |
|---|---|---|---|
| `[0]` | `0x07` 报文 ID | 不等于 `0x07` 直接丢弃 | `hid.cpp:196` |
| `[1]` | 设备标记：高半字节 `0x10`=USB 有线 / `0x20`=2.4G；bit1 是充电位 | 先 `&0xFD` 抹掉充电位再取高半字节 | `hid.cpp:193,197-206` |
| `[2]` | 当前 DPI 档（低 4 位） | `>6` 归 0 | `hid.cpp:207-208` |
| `[3..4]` | DPI X，uint16 LE | 超出 `50..26000` 归 0 | `hid.cpp:209-211` |
| `[5..6]` | DPI Y，uint16 LE | 同上 | `hid.cpp:210-212` |
| `[7]` | 状态位，`&0x02` = 充电中 | — | `hid.cpp:215` |
| `[8]` | 电量百分比 | `>100` 视为无效（-1） | `hid.cpp:213-214` |
| `[9]` | 附加充电标志：`==0x01` 或 `==0x02` 也算充电 | — | `hid.cpp:215` |

读法：`ReadFile` + `OVERLAPPED`，后台常驻一个 pending 读，事件驱动或约 3 秒一帧；取不到就用缓存/默认值，**不要**把它当同步查询（`hid.cpp:16-17,243-357`）。

兜底：个别固件把状态塞进 33B 特征报，源码有 `parse_feature_status`（`hid.cpp:221-240`），但真机 `24AE:1411` 未复现，字段布局本身也标了「按任务书」。**U**：该兜底布局不可信，建议 Rust 侧不实现。

---

## 3. 命令表

说明：

- `AB` = 当前配置组 bank = `0x08 + 4*group`（组 0→`0x08`、组 1→`0x0C`、组 2→`0x10`），`hid.cpp:547-548,631,841`。
- 除特别标注 `bank=0x00` / `bank=0x01` 外，所有寄存器命令的 bank 都是 `AB`。
- 「回读」= 写完 `30ms` 后按同样 addr/bank/len 读一次并逐字节比对，不等即重试（`hid.cpp:780-788`）。
- 下表的 `opcode` 就是帧里 `[2]` 那个字节；寄存器类命令全是 `0xA4`（读）/`0xA5`（写），靠 `addr/bank` 区分。

### 3.1 总表（51 条）

| # | 功能 | opcode | 请求 payload（`[3]`len / `[4]`addr / `[5]`bank / `[8..]`data） | 响应布局 | 取值范围 | 单位换算 | 出处 |
|---|---|---|---|---|---|---|---|
| 1 | 解锁 | `0xA3` | `len=00 addr=00 bank=00`，无 data | `[0]=ACK`（观测 `01 91 …`） | — | — | `hid.cpp:668-687` |
| 2 | 读寄存器（通用） | `0xA4` | `len=1..25 addr bank`，无 data | `[0]=ACK`，`[4..4+len)`=数据 | len `1..25` | — | `hid.cpp:689-745` |
| 3 | 写寄存器（通用） | `0xA5` | `len=1..25 addr bank`，`[8..8+len)`=data | 不解析应答，靠回读 | len `1..25` | — | `hid.cpp:747-793` |
| 4 | 鼠标主控固件版本 | `0xA4` | `len=04 addr=10 bank=00` | 4B，uint32 LE | `1..99999` | `v/100` 与 `v%100` 拼 `V1.45` | `hid.cpp:915-930` |
| 5 | 设备信息块 | `0xA4` | `len=0E addr=00 bank=00` | 14B：VID/PID/型号/magic | — | — | `re/firmware-report.md:85-96` |
| 6 | 电量 | `0x07` 输入报 | 无（设备主动上报，`ReadFile`） | `[8]` | `0..100`，`>100` 无效 | 1 = 1 % | `hid.cpp:213-214` |
| 7 | 充电状态 | `0x07` 输入报 | 同上 | `[1].bit1`、`[7]&0x02`、`[9]==1/2` | bool | 任一成立即充电 | `hid.cpp:215` |
| 8 | 连接方式 | `0x07` 输入报 | 同上 | `[1]` 高半字节 | `0x10` / `0x20` | 有线 / 2.4G | `hid.cpp:197-206` |
| 9 | DPI X 表 读 | `0xA4` | `len=2n addr=88 bank=AB` | `2n` B，每档 uint16 LE | `50..26000` | 1 = 1 DPI | `hid.cpp:859-860` |
| 10 | DPI X 表 写 | `0xA5` | `len=2n addr=88 bank=AB`，data=`2n` B | 回读 | 同上 | 同上 | `hid.cpp:860,989` |
| 11 | DPI Y 表 读 | `0xA4` | `len=2n addr=C8 bank=AB` | 同 X | 同上 | 同上 | `hid.cpp:861` |
| 12 | DPI Y 表 写 | `0xA5` | `len=2n addr=C8 bank=AB` | 回读 | 同上 | 同上 | `hid.cpp:990` |
| 13 | 档位数 读 | `0xA4` | `len=01 addr=96 bank=AB` | 1B = `n-1` | `0..6` | 档数 `n` = 值+1（1..7） | `hid.cpp:849-857` |
| 14 | 档位数 写 | `0xA5` | `len=01 addr=96 bank=AB`，data=`n-1` | 回读 | `0..6` | 同上 | `hid.cpp:991`、`config.cpp:533` |
| 15 | 当前 DPI 档 读 | `0xA4` | `len=01 addr=98 bank=AB` | 1B 索引 | `0..6` | 0 基 | `hid.cpp:874` |
| 16 | 当前 DPI 档 写 | `0xA5` | `len=01 addr=98 bank=AB`，data=idx | 回读 | `0..n-1` | 0 基 | `hid.cpp:992`、`config.cpp:504` |
| 17 | 回报率 读 | `0xA4` | `len=01 addr=80 bank=AB` | 1B 码 | 见 3.4 码表 | 码→Hz | `hid.cpp:870` |
| 18 | 回报率 写 | `0xA5` | `len=01 addr=80 bank=AB`，data=码 | 回读 | 见 3.4 | 同上 | `hid.cpp:993`、`config.cpp:20-23` |
| 19 | 按键扫描率 读 | `0xA4` | `len=01 addr=81 bank=AB` | 1B | `3..6` | 3→1000Hz、4→2000、5→4000、6→8000 | `hid.cpp:871`、`config.cpp:520-521` |
| 20 | 按键扫描率 写 | `0xA5` | `len=01 addr=81 bank=AB`，data=`3..6` | 回读 | `3..6` | 同上 | `hid.cpp:994` |
| 21 | 静默高度 LOD 读 | `0xA4` | `len=01 addr=84 bank=AB` | 1B | `1..11` | `(code+9)/10` mm（1.0..2.0） | `hid.cpp:872`、`config.cpp:508-509` |
| 22 | 静默高度 LOD 写 | `0xA5` | `len=01 addr=84 bank=AB` | 回读 | `1..11` | 同上 | `hid.cpp:995` |
| 23 | 移动同步 读 | `0xA4` | `len=01 addr=85 bank=AB` | 1B | `0` / `1` | 0 关 1 开 | `hid.cpp:873` |
| 24 | 移动同步 写 | `0xA5` | `len=01 addr=85 bank=AB` | 回读 | `0` / `1` | 同上 | `hid.cpp:996` |
| 25 | 按键去抖 读 | `0xA4` | `len=01 addr=C0 bank=AB` | 1B | `0..255`（实测默认 4，预设 0） | **U**（疑似 ms，源码无换算） | `hid.cpp:875`、`config.cpp:636` |
| 26 | 按键去抖 写 | `0xA5` | `len=01 addr=C0 bank=AB` | 回读 | 同上 | **U** | `hid.cpp:997` |
| 27 | 抬起延迟 读 | `0xA4` | `len=01 addr=C1 bank=AB` | 1B | 实测默认 2，预设 0 | **U**（源码无换算） | `hid.cpp:876` |
| 28 | 抬起延迟 写 | `0xA5` | `len=01 addr=C1 bank=AB` | 回读 | 同上 | **U** | `hid.cpp:998` |
| 29 | 休眠时间 读 | `0xA4` | `len=01 addr=C2 bank=AB` | 1B | `2..120`，或 `255` | 1 = 1 分钟；255=永不 | `hid.cpp:877`、`config.cpp:512-513` |
| 30 | 休眠时间 写 | `0xA5` | `len=01 addr=C2 bank=AB` | 回读 | 同上 | 同上 | `hid.cpp:999` |
| 31 | 直线/波纹修正 读 | `0xA4` | `len=01 addr=C3 bank=AB` | 1B 位域 | `0..3` | bit0=1 关直线、bit1=1 关波纹；`0x03`=全关 | `hid.cpp:878`、`config.cpp:450-458` |
| 32 | 直线/波纹修正 写 | `0xA5` | `len=01 addr=C3 bank=AB` | 回读 | `0..3` | 同上 | `hid.cpp:1000` |
| 33 | 传感器角度 读 | `0xA4` | `len=01 addr=C4 bank=AB` | 1B，int8 | `-128..127` | 1 = 1° | `hid.cpp:879`、`config.cpp:510-511` |
| 34 | 传感器角度 写 | `0xA5` | `len=01 addr=C4 bank=AB` | 回读 | `-128..127` | 同上；**是否被固件消费 = U** | `hid.cpp:1001` |
| 35 | 玻璃/表面追踪 读 | `0xA4` | `len=01 addr=C5 bank=AB` | 1B | `0` / `1` | 0 关 1 开 | `hid.cpp:880` |
| 36 | 玻璃/表面追踪 写 | `0xA5` | `len=01 addr=C5 bank=AB` | 回读 | `0` / `1` | 同上 | `hid.cpp:1002` |
| 37 | 无线射频策略 读 | `0xA4` | `len=01 addr=D8 bank=AB` | 1B | `0` / `1` | 0=智能调节 1=满格射频 | `hid.cpp:881`、`config.cpp:516-517` |
| 38 | 无线射频策略 写 | `0xA5` | `len=01 addr=D8 bank=AB` | 回读 | `0` / `1` | 同上 | `hid.cpp:1003` |
| 39 | 低电提示 读 | `0xA4` | `len=01 addr=D9 bank=AB` | 1B | `0` / `1` | 0 关 1 开 | `hid.cpp:882` |
| 40 | 低电提示 写 | `0xA5` | `len=01 addr=D9 bank=AB` | 回读 | `0` / `1` | 同上 | `hid.cpp:1004` |
| 41 | 性能块 读 | `0xA4` | `len=07 addr=DC bank=AB` | 7B | 每字节 `0..5` | 模式等级：0=办公 … 5=狂暴竞技 | `hid.cpp:897-905`、`ui_v2.cpp:2141-2148` |
| 42 | 性能块 写 | `0xA5` | `len=07 addr=DC bank=AB`，data=7B | 回读 | 同上 | 同上；**逐字节字段名 = U** | `hid.cpp:1005`、`config.cpp:567` |
| 43 | 通讯协议 读 | `0xA4` | `len=01 addr=60 bank=00` | 1B | `0` / `2` | 0=高效 turbo，2=初始协议 | `hid.cpp:907-913` |
| 44 | 通讯协议 写 | `0xA5` | `len=01 addr=60 bank=00` | 回读 | `0` / `2` | 同上 | `hid.cpp:1016-1019`、`config.cpp:588-597` |
| 45 | 板载配置组 读 | `0xA4` | `len=01 addr=0C bank=01` | 1B | `0..2` | 组号；读失败按 1 处理 | `hid.cpp:624-631,833-841` |
| 46 | 板载配置组 切换 | `0xA5` | `len=01 addr=0C bank=01`，data=组号 | 回读 | `0..2` | 切完 `AB=0x08+4*group` | `hid.cpp:957-972` |
| 47 | 指针速度（Windows） | 无（设备侧 **U**） | — | — | UI `1..11` 档 | `SPI_SETMOUSESPEED`，实际值 `1,2,4,6,8,10,12,14,16,18,20` | `ui_v2.cpp:469-493` |
| 48 | 改键 读 | **U** | — | — | — | — | `ui_v2.cpp:1652,1840` |
| 49 | 改键 写 | **U** | — | — | — | — | 同上 |
| 50 | LED / 灯效 | **U** | — | — | — | — | `ui_v2.cpp:1925` |
| 51 | 接收器固件版本 | **U** | — | — | — | — | `hid.cpp:916-917` |

**共 51 条命令；整条 UNKNOWN = 5 条（#47 设备侧、#48、#49、#50、#51）。** 表里另外出现的 `**U**`（#25 去抖单位、#27 抬起延迟单位、#34 角度生效性等）是**字段级** UNKNOWN，统一记在第 7 节，不重复计入这 5 条。

### 3.2 关键命令逐字节

#### 3.2.1 解锁 `0xA3`

```
offset  00 01 02 03 04 05 06 07 08 …
value   06 A5 A3 00 00 00 00 …  （[3] 起共 30 字节 0）
```
- 只有 `[0][1][2]` 被赋值，其余零初始化（`hid.cpp:673-676`）。
- 写完必须 `Sleep(30)`，否则紧随的写命令被设备忽略（`hid.cpp:684-685`）。
- 读命令**不需要**解锁（`raw_read` 里没有 `unlock`，`hid.cpp:689-745`）。

#### 3.2.2 读 `0xA4`（以读固件版本 `00:10` 4 字节为例）

```
请求: 06 A5 A4 04 10 00 00 00 00 …（后 25 字节全 0）
应答: 01 ?? ?? ?? 91 00 00 00 00 …（[0]=ACK，[4..7]=91 00 00 00 → V1.45）
```
- 数据偏移是 `4`，不是 `8`（`hid.cpp:65`）。
- `len` 最大 25（`hid.cpp:695-698`）。

#### 3.2.3 写 `0xA5`（以 `bank 0x00 / addr 0x08` 写 1 字节为例）

```
解锁: 06 A5 A3 00 00 00 00 00 00 00 00 …（[3] 起全 0，共 33 字节）
写  : 06 A5 A5 01 08 00 00 00 <val> 00 …（[9] 起补 0 到 33 字节）
判据: 30ms 后 06 A5 A4 01 08 00 00 00 … → 应答 [4] 必须等于 <val>
```
- 数据从 `[8]` 起（`hid.cpp:769-771`）。
- 不等就重试，`kWriteAttempts=3`，每次重试都重新解锁（`hid.cpp:759-760`）。

#### 3.2.4 读快照（一次完整读取的顺序，Rust 建议照抄）

| 步骤 | 读什么 | 长度 | 出处 |
|---|---|---|---|
| 1 | `bank 01 / addr 0C` → 当前组 | 1 | `hid.cpp:833-841` |
| 2 | `AB / 96` → 档位数原始值 | 1 | `hid.cpp:849-857` |
| 3 | `AB / 88` → DPI X 表 | `2n` | `hid.cpp:860` |
| 4 | `AB / C8` → DPI Y 表 | `2n` | `hid.cpp:861` |
| 5 | `AB / 80,81,84,85,98,C0,C1,C2,C3,C4,C5,D8,D9` | 各 1 | `hid.cpp:869-895` |
| 6 | `AB / DC` → 性能块 | 7 | `hid.cpp:897-905` |
| 7 | `bank 00 / 60` → 通讯协议（失败按 0） | 1 | `hid.cpp:907-913` |
| 8 | `bank 00 / 10` → 固件版本（失败留空） | 4 | `hid.cpp:915-930` |
| 9 | 状态广播缓存（不阻塞） | 19 | `hid.cpp:932-933` |

一共 9 组、19 次读。任何一步失败，`snapshot` 直接返回失败（第 7、8 步例外，容忍失败）。

### 3.3 写入依赖顺序（不能乱）

必须按这个顺序写，否则档位数变化后表长度对不上（`hid.cpp:28-29,988-1006`、`config.cpp:549-567`）：

```
0x88 (DPI X 表) → 0xC8 (DPI Y 表) → 0x96 (档位数) → 0x98 (当前档) →
0x80 (回报率) → 0x81 (按键扫描率) → 0x84 (LOD) → 0x85 (移动同步) →
0xC0 (去抖) → 0xC1 (抬起延迟) → 0xC2 (休眠) → 0xC3 (修正位) →
0xC4 (角度) → 0xC5 (玻璃) → 0xD8 (射频) → 0xD9 (低电) →
0xDC (性能块，必须在 0x80 之后) → 最后 bank 0x00:0x60 (通讯协议)
```

`build_updates` 只下发与 baseline 不同的项（`config.cpp:551-567`），但**顺序不能改**。

### 3.4 码表

回报率（`config.cpp:20-23`）：

| 码 | `0x08` | `0x04` | `0x02` | `0x01` | `0x84` | `0x82` | `0x81` |
|---|---|---|---|---|---|---|---|
| Hz | 125 | 250 | 500 | 1000 | 2000 | 4000 | 8000 |

**坑**：`0x81` 既是「8000Hz 的码值」，又是「按键扫描率的寄存器地址」。写回报率时它出现在 data 位，写按键扫描率时它出现在 addr 位，别混。

按键扫描率（`config.cpp:520-521`、`ahub_pages.inc:705,709`）：

| data | 3 | 4 | 5 | 6 |
|---|---|---|---|---|
| Hz | 1000 | 2000 | 4000 | 8000 |

性能模式（`ui_v2.cpp:2141-2148`，`0xDC` 每字节的取值）：

| 值 | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| 模式 | 办公 | 均衡 | 火力 | 超核 | 竞技超核 | 狂暴竞技 |

按回报率的可用子集（`ui_v2.cpp:2089-2100,2174`）：

| 回报率 | 允许的模式值 |
|---|---|
| 125 / 250 | 0..1 |
| 500 | 0..2 |
| 1000 / 2000 | 0..5 |
| 4000 / 8000 | 3..5 |

LOD（`config.cpp:508-509`、`ahub_pages.inc:870-881`）：`mm = (code + 9) / 10`，code `1..11` → `1.0..2.0mm`。

修正位（`config.cpp:450-458`）：`bits = (linear?0:1) | (ripple?0:2)`，即 **bit=1 表示关闭**，全关 = `0x03`，全开 = `0x00`。

---

## 4. 文档里有、但这台 VT3S 上被拒 / 被隐藏的项

### 4.1 状态表

| 项 | 状态 | 证据 | 对实现的影响 |
|---|---|---|---|
| `bank 0x02 / 0x03 / 0x04 / 0x05` 整段 | **被拒**：ACK `0x00` | `re/firmware-report.md:274-276`（`02:00 FAIL ACK=0x00`、`04:00 FAIL ACK=0x00`）、`ahub_hid_protocol.md:15,66-69` | 这段地址空间在本型号未实现；若把「角度/传感器模式」放在这里，永远读不到。必须把 `0x00` 当「不支持」而不是「超时」 |
| 按键扫描率 `0x81` | **隐藏**：固件消费，官方 UI 没做 | `ahub_pages.inc:703-705`（「官方 A HUB 的 UI 没有这一项…只在 supKeyScanRate 能力位里留了接口，界面没做」）、`ui_v2.cpp:2180-2181` | 我们的 UI 自己补了这一项并标「实验」；写后回读只证明寄存器接受，**是否真跑 8K 扫描 = U** |
| 传感器角度 `0xC4` | **半可用**：寄存器在，生效性未证 | `hid.cpp:879,1001` 读写都走通；`ahub_hid_protocol.md:32-39`（`setSensorAngle` 受 `supSensorAngle` 能力位控制，不支持直接打印 not supported） | 能读能写能回读，但**固件是否真拿它改坐标 = U**；要靠「改角度 + 前后 diff」反推 |
| 8000Hz 回报率（码值 `0x81`） | **半可用**：码在表里、UI 可选 | `config.cpp:22`、`ahub_pages.inc:761-779`、`ui_v2.cpp:2097,2174` | 8K 无线要 `supWireless8KSwitch`（`ahub_hid_protocol.md:25`）；本机是否接受写入 = U |
| 性能模式在低回报率下 | **被限**：UI 灰掉 + 不登记命中区 | `ui_v2.cpp:2089-2100,2154-2172,2174` | 125/250 只允许模式 0..1；500 允许 0..2；4000/8000 允许 3..5 |
| 65 字节信息块（`0x41`） | **不可用** | `re/firmware-report.md:62-72` | 版本只能从 `bank 00:10` 拿 |
| 正常模式下的 `bank 00:04` | **误导**：恒为 `0x4611` | `re/firmware-report.md:85,91-92` | 不能当 PID / bootloader 判据 |
| 接收器 0.41 / 1.6 版本 | **读不到**：不在 bank 寄存器里 | `hid.cpp:916-917`（0x7D2–0x7E0 消息族）、`re/firmware-report.md:281-284` | 保持空，不显示假版本 |

### 4.2 型号伪装：源码/脚本里的原始字节序列

伪装点是 `bank 0x00 / addr 0x08`（4 字节字的低字节，`0x5A`=90 → `0x5B`=91）。寄存器原值：

```
bank=00 addr=08 len=14 data.5A.00.00.00.DE.C2.59.A0.91.00.00.00.00.00
```

原样字节序列（`ahub_hid_protocol.md:101-106`，实测记录一字未改）：

```
before=90   write ok   after=91     (bank 0, addr 0x08, 0x5A -> 0x5B)
A HUB 1.7.0 启动 -> 正常连上鼠标 -> 性能页/回报率/模式全部正常，无掉线、无变砖
before=91   write ok   after=90     (已还原)
```

对应的帧（按 `hid.cpp:762-771` 的布局展开，`<val>` 就是 0x5B / 0x5A）：

```
解锁: 06 A5 A3 00 00 00 00 00 00 00 00 …（[3] 起全 0，共 33 字节）
写  : 06 A5 A5 01 08 00 00 00 <val> 00 …（[9] 起补 0 到 33 字节）
回读: 06 A5 A4 01 08 00 00 00 00 …（[8] 起补 0，应答 [4] == <val>）
```

脚本里的写法（`spoof_loop.ps1:4,18`）：

```powershell
.\hid_rw.ps1 -Mode write -Bank 0 -Addr 8 -Val $id      # $id 遍历 0x55..0x63
.\hid_rw.ps1 -Mode write -Bank 0 -Addr 8 -Val 90       # 还原
```

`hid_rw.ps1:15-19` 的组帧函数与 `hid.cpp` 完全一致：`f[0]=0x06; f[1]=0xA5; f[2]=cmd; f[3]=len; f[4]=addr; f[5]=bank; data 从 f[8] 起`。

**边界**：伪装只骗宿主软件（A HUB 按 ModelID 选能力表），**不会让固件长出新寄存器**；`bank 02–05` 仍然 ACK `0x00`（`ahub_hid_protocol.md:107-111`）。

---

## 5. 传感器虚拟偏移（`virtual_offset_core.h`）

> 这一节**完全是主机侧算法**，不写设备、不发 HID 命令（`common.h:216-217`：「仅用于 Tuner 内的轨迹预览与统计，不写入鼠标板载」）。

### 5.1 物理模型

刚体平面运动（`virtual_offset_core.h:3-7`）：

```
v_sensor = v_pivot + ω × R(φ)·r0
v_pivot  = v_sensor − ω × R(φ)·r0
```

`r0` 是「传感器 → 虚拟枢轴」的固定矢量，在**设备坐标系**里固定；设备转过 `φ` 后它也跟着转，所以必须用 `R(φ)·r0`。

### 5.2 参数（`Config`，`virtual_offset_core.h:15-24`）

| 字段 | 默认 | 量纲 | 含义 |
|---|---|---|---|
| `dpi` | 1600.0 | count/inch | 当前档 DPI，用于 mm→count |
| `r_mm` | 12.0 | mm | 枢轴到传感器的力臂 |
| `r_dir_deg` | 90.0 | 度 | `r0` 初始方向（90 = 鼠标尾部 +y） |
| `win` | 8 | 帧 | ω 估计滑窗；`configure` 夹到 `2..32`（`:30-31`） |
| `gate_counts` | 1.0 | count/帧 | 窗口平均每帧位移门限，低于它直接透传 |
| `phi_leak` | 0.002 | 1/帧 | φ 每帧泄漏比例（0.2%），防长期直线漂移 |
| `phi_max_deg` | 120.0 | 度 | φ 限幅 |
| `enable` | true | — | 总开关 |

### 5.3 状态变量（`Filter`，`virtual_offset_core.h:80-84`）

| 变量 | 类型 | 初值 | 含义 |
|---|---|---|---|
| `bx_[64]`, `by_[64]` | double×64 | 0 | 环形缓冲，存最近 64 帧的 dx/dy |
| `head_` | int | 0 | 写指针，`head_ = (head_+1) & 63` |
| `n_` | int | 0 | 已推入帧数（上限 64） |
| `omega_` | double | 0 | 最近一次估计的角速度，rad/帧 |
| `phi_` | double | 0 | 积分得到的累计转角，rad |
| `last_out_` | double | 0 | 上一次输出向量的模（仅诊断用） |

### 5.4 伪代码（逐行对应源码）

```
# 每来一帧原始位移 (dx, dy)（单位：count，可正可负）调用一次
step(dx, dy):
    ox, oy = dx, dy                      # 默认透传（:41）
    ring[head] = (dx, dy); head = (head+1) & 63
    if n < 64: n += 1

    W = win
    if n < 2*W or not enable: return (dx, dy)          # 冷启动，:46

    ax=ay=bx=by=0                                  # 以下所有 ring 索引都对 64 取模（& 63）
    for k in 0..W-1:
        ax += ring[head-1-k].x ;  ay += ring[head-1-k].y    # 最近 W 帧
        bx += ring[head-1-W-k].x; by += ring[head-1-W-k].y  # 再往前 W 帧
    # 两段窗口的和，用来做「角度差分」：atan2(近窗) - atan2(远窗)

    if sqrt(ax*ax + ay*ay) / W < gate_counts: return (dx, dy)   # :55 静止/微动门限

    d = atan2(ay, ax) - atan2(by, bx)      # rad
    wrap d into (-pi, pi]                  # :58-59
    omega = d / W                          # rad/帧（:60）

    phi = phi * (1 - phi_leak) + omega     # rad，一阶泄漏积分（:62）
    phi = clamp(phi, -phi_max_deg*pi/180, +phi_max_deg*pi/180)  # :63-65

    r_counts = r_mm * dpi / 25.4           # mm * count/inch / (mm/inch) = count（:67）
    a  = r_dir_deg*pi/180 + phi
    rx = r_counts * cos(a)                 # count（:70）
    ry = r_counts * sin(a)

    ox = dx - (-omega * ry)                # :72
    oy = dy - ( omega * rx )               # :73
    return (ox, oy)
```

### 5.5 量纲与积分步长

| 量 | 量纲 | 说明 |
|---|---|---|
| `dx, dy` | count | 鼠标原始位移，1 count = 25.4/dpi mm |
| `omega` | rad / 帧 | **积分步长 = 1 帧**，不是秒 |
| `phi` | rad | 由 `omega` 逐帧累加 |
| `phi_leak` | 1/帧 | 每帧按 `phi *= (1-0.002)` 泄漏 |
| `r_counts` | count | `r_mm * dpi / 25.4` |
| `gate_counts` | count/帧 | 窗内平均位移模长 |

换算：1000Hz 时 1 帧 = 1ms，所以 `rad/帧 × 1000 = rad/s`。`ahub_hid_protocol.md:49-53` 的实测换算：`r=12mm`、`ω=1000°/s` → 209.4 mm/s → 13,193 counts/s → **13.2 counts/帧**（1600 DPI / 1000Hz）。

Rust 侧照抄时注意两点：

1. 环形缓冲用 `[f64; 64]` + 位与索引，别用 `Vec`/`VecDeque`（内核态不能用 STL，源码就是为此写的，`:1-2`）。
2. `atan2(0,0)` 返回 0，`bx=by=0` 的冷启动帧会算出 `d=0-0=0`，但因为 `n>=2W` 才启动，实际不会踩到；移植时保留 `n < 2*W` 早退即可。

---

## 6. Rust 实现要点（windows-rs）

### 6.1 crate 与 feature

```toml
[dependencies]
windows = { version = "0.58", features = [
  "Win32_Foundation",
  "Win32_Devices_HumanInterfaceDevice",      # HidD_*, HidP_*, HIDP_CAPS
  "Win32_Devices_DeviceAndDriverInstallation",# SetupDi*
  "Win32_Storage_FileSystem",                # CreateFileW
  "Win32_System_IO",                         # CancelIoEx / GetOverlappedResult
  "Win32_Security",                          # GENERIC_READ 等（部分版本在此）
] }
```

### 6.2 调用链与关键参数

| 步骤 | API | 关键参数 | 坑 |
|---|---|---|---|
| 枚举 | `SetupDiGetClassDevsW(&GUID_DEVINTERFACE_HID, None, None, DIGCF_PRESENT \| DIGCF_DEVICEINTERFACE)` | 返回 `HDEVINFO`，`INVALID_HANDLE_VALUE` 要判 | 用完必须 `SetupDiDestroyDeviceInfoList` |
| 遍历 | `SetupDiEnumDeviceInterfaces` | `index` 从 0 递增，返回 `false` + `ERROR_NO_MORE_ITEMS` 就是结束 | 不要用 `GetLastError` 判正常结束以外的错误 |
| 取路径 | `SetupDiGetDeviceInterfaceDetailW` | 先传 `None` 拿 `needed`，再分配缓冲；**`cbSize` 必须设 `size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>()`**（x64 = 8，x86 = 6） | 这一步写错 90% 报 `ERROR_INVALID_USER_BUFFER` |
| 打开 | `CreateFileW(path, GENERIC_READ\|GENERIC_WRITE, FILE_SHARE_READ\|FILE_SHARE_WRITE, None, OPEN_EXISTING, 0, None)` | 见 1.4 | 共享位必须给，否则 A HUB 开着就打不开；但共享 = 会抢通道 → 见 2.3 |
| 能力 | `HidD_GetAttributes(handle, &mut HIDD_ATTRIBUTES)` | 先 `attributes.Size = size_of::<HIDD_ATTRIBUTES>() as u32` | 不设 Size 直接失败 |
| 预解析 | `HidD_GetPreparsedData(handle, &mut preparsed)` | 句柄需**读**权限 | 写-only 句柄返回 `false`，caps 全 0，端点选不出来 |
| 取 caps | `HidP_GetCaps(preparsed, &mut caps)` | 返回 `HIDP_STATUS_SUCCESS`（`0x00110000`）才算成功 | `InputReportByteLength` / `OutputReportByteLength` / `FeatureReportByteLength` 都**含 1 字节 report ID** |
| 释放 | `HidD_FreePreparsedData(preparsed)` | 必须配对 | 漏掉会泄漏内核缓冲 |
| 发命令 | `WriteFile(ctrl, frame.as_ptr(), 33, &mut written, None)` | 缓冲 `[0]=0x06`，33 字节 | 少写 1 字节（32）设备不认；`written` 必须 == 33 |
| 取应答 | `HidD_GetFeature(feature, buf.as_mut_ptr(), 33)` | 调用前 `buf[0]=0x08` | 返回后 `[0]` 是 ACK，不是 report ID |
| 读状态 | `ReadFile(status, buf, 19, None, Some(&mut overlapped))` | 句柄必须 `FILE_FLAG_OVERLAPPED` 打开 | 同步句柄传 OVERLAPPED 会 `ERROR_INVALID_PARAMETER` |
| 取消 | `CancelIoEx(handle, Some(&overlapped))` | 只取消该句柄上该 OVERLAPPED 的 IO | 必须在 `CloseHandle` **之前**调用，否则 IRP 泄漏 |
| 收割 | `GetOverlappedResult(handle, &overlapped, &mut got, false)` | `false` = 不等待 | 取消后也要调一次，把状态清干净 |

`HidD_SetFeature`：**本协议不用**。源码只声明未调用（`hid_rw.ps1:6` 有声明，`hid.cpp` 无调用）。设备是否接受 feature-write 路径 = **U**。

### 6.3 同步 vs OVERLAPPED

| 句柄 | 打开 flags | 传输方式 | 原因 |
|---|---|---|---|
| 控制（写命令） | `0`（同步） | `WriteFile(..., None)` | 33 字节，几十微秒返回；同步最简单，避免 OVERLAPPED 生命周期 |
| 应答（取 feature） | `0`（同步） | `HidD_GetFeature` | 该 API 本身没有 OVERLAPPED 版本 |
| 状态（输入报） | `FILE_FLAG_OVERLAPPED` | `ReadFile` + `OVERLAPPED` + 事件 | 设备可能几秒才发一帧，绝不能在 UI 线程同步等 |

对应源码：`hid.cpp:585-588`（同步）、`hid.cpp:614-619`（OVERLAPPED）、`hid.cpp:244-253`（`OVERLAPPED` 与事件常驻结构体）。

### 6.4 句柄复用时的 cancel 顺序（照抄这段顺序）

```
detach(handle):
    if pending and event != null:
        CancelIoEx(handle, &overlapped)          # 1. 取消
        WaitForSingleObject(event, 50)           # 2. 等 IRP 回来（上限 50ms）
        GetOverlappedResult(handle, &overlapped, &got, false)  # 3. 收割，忽略结果
    pending = false
    handle = INVALID_HANDLE_VALUE
    CloseHandle(event)                           # 4. 先关事件
    CloseHandle(handle)                          # 5. 最后关设备
```

顺序错误的后果：

- 先 `CloseHandle(handle)` 再 `CancelIoEx` → 取消无效，IRP 永不完成（句柄号被复用后甚至会取消别人的 IO）。
- 不调 `GetOverlappedResult` 就复用 `OVERLAPPED` 结构 → 内核还握着指针，`ERROR_IO_PENDING` 永远不消。
- `OVERLAPPED` 必须是 `Box`/`Pin` 住的稳定地址（Rust 里别放在会移动的 `Vec` 里）。

源码出处：`hid.cpp:287-303`（`reader_detach_locked`）、`hid.cpp:646-653`（`close`）。

### 6.5 骨架

```rust
struct Hub {
    ctrl: HANDLE,
    feature: HANDLE,
    status: Option<HANDLE>,
    status_ov: Option<Box<OVERLAPPED>>,
    status_ev: Option<HANDLE>,
    status_buf: [u8; 19],
    bank: u8,          // AB
    group: u8,
    lock: Mutex<()>,   // 一把锁串起「写命令 + 取应答」
}

impl Hub {
    fn frame(cmd: u8, len: u8, addr: u8, bank: u8, data: &[u8]) -> [u8; 33] {
        let mut f = [0u8; 33];
        f[0] = 0x06; f[1] = 0xA5; f[2] = cmd; f[3] = len; f[4] = addr; f[5] = bank;
        f[8..8 + data.len()].copy_from_slice(data);   // 注意是 8，不是 4
        f
    }

    fn read_reg(&self, bank: u8, addr: u8, len: u8) -> Result<Vec<u8>, Error> {
        for _ in 0..4 {                                // kReadCommandTries
            let f = Self::frame(0xA4, len, addr, bank, &[]);
            write_all(self.ctrl, &f)?;
            for poll in 0..12 {                        // kReadPolls
                sleep_ms(if poll == 0 { 20 } else { 10 });
                let mut r = [0u8; 33];
                r[0] = 0x08;
                if !get_feature(self.feature, &mut r) { continue; }
                match r[0] {
                    0x02 => continue,                  // busy：继续轮询，不重发
                    0x01 => return Ok(r[4..4 + len as usize].to_vec()), // 数据在 4
                    ack  => return Err(Error::Ack(ack)), // 0x00 = 不支持
                }
            }
            sleep_ms(30);
        }
        Err(Error::Timeout)
    }
}
```

### 6.6 其它容易踩的点

1. **`WriteFile` 的 `written` 必须等于 33**，源码显式检查（`hid.cpp:678-680,710-712,773-775`）。
2. **不要在 `0x02` 忙的时候重发命令**，源码注释写明会「和 A HUB 的写入互相打断」（`hid.cpp:717-718`）。只有整轮 12 次轮询都忙，才允许重发。
3. **`HidD_GetFeature` 与 `ReadFile` 的 report ID 语义不同**：前者要把 ID 填在 `buf[0]`、返回后 `buf[0]` 被数据覆盖；后者返回的缓冲 `[0]` 就是 report ID（`0x07`）。
4. **端点选择按 caps 而不是按 mi 编号**，`mi_00` 在部分机器上是系统鼠标（`hid.cpp:7-8`）。
5. **`INVALID_HANDLE_VALUE` 等于全 1（`-1isize as HANDLE`），不是 0**；Rust 里别拿 `is_null()` 判断，要比 `== INVALID_HANDLE_VALUE`。

---

## 7. UNKNOWN 汇总（12 项）

| # | 缺什么 | 现状 | 需要什么才能补上 |
|---|---|---|---|
| U1 | 响应 `[1..3]` 三字节含义 | 源码不解析；只观测到解锁应答形如 `01 91 …`（`hid.cpp:26`） | 抓 A HUB 的解锁/读应答原始 33 字节做对比 |
| U2 | `0xC0` 去抖单位与步进 | 只知道默认 4、预设 0（`config.cpp:636`、`ahub_pages.inc` 无单位） | A HUB 字符串/固件常量，或改值测双击窗口 |
| U3 | `0xC1` 抬起延迟单位与步进 | 默认 2、预设 0（`hid.cpp:876`、`config.cpp:637`） | 同上 |
| U4 | `0xDC..0xE2` 七个字节的字段名/位域 | 只知每字节取 `0..5` 是模式等级，7 个槽位按 125/250/500/1k/2k/4k/8k 排（`ui_v2.cpp:2082-2087,2137`） | 逐槽改值 + 观察 UI，或反汇编 A HUB 的写路径 |
| U5 | 65 字节（`0x41`）报文路径的正确用法 | 本机 `rid 0/1 = err 87`，全不可用（`re/firmware-report.md:66-68`） | 换固件/换型号复测，或找到支持 0x41 的接口 |
| U6 | `0xC4` 角度是否真被固件消费 | 可读写可回读，但 A HUB 用 `supSensorAngle` 门控（`ahub_hid_protocol.md:32-39`） | 伪装 ModelID 让 A HUB 露出角度控件后做 diff |
| U7 | 8000Hz 是否真跑得起来 | 码值 `0x81` 在表里（`config.cpp:22`），写后能回读 | 用高频计数器/示波器实测报告间隔 |
| U8 | 接收器 0.41 / 1.6 版本的消息族 | `hid.cpp:916-917` 明确「不在 bank 寄存器里（0x7D2–0x7E0 消息族）」 | 逆向该消息族的 opcode |
| U9 | 改键的寄存器地址 | UI 只画不算（`ui_v2.cpp:1652`）；线索：`bank 06/0A` 是 4 字节一组的表（`ahub_hid_protocol.md:14,70,74`） | 改一个键 + 全 bank diff |
| U10 | LED / 灯效寄存器 | 源码注释「灯效寄存器位置确认前不写设备」（`ui_v2.cpp:1925`） | 同上 |
| U11 | 超过 25 字节的分片语义 | 源码无分片逻辑（`hid.cpp:58`） | 找一个 >25 字节的表试读，看是否要 addr 递增拼接 |
| U12 | 写完是否需要拔插/重启才生效 | 代码只做回读，不做重载（`hid.cpp:782-786`） | 逐项改值后不断电观察，或找 A HUB 的 commit 动作 |

---

## 附录 A：复现命令（只读为主）

```powershell
# 1) 读固件版本（期望 91 00 00 00 -> V1.45）
cd C:\Users\c\Documents\Codex\2026-12-23\new-chat-5
.\_probe_list.exe 00:10:4

# 2) 读设备信息块（期望 AE 24 00 00 11 46 00 00 5A ...）
.\_probe_list.exe 00:00:14

# 3) 特征报文自检（33 字节可用，65 字节不可用）
cd work
.\feat.exe 6 33
.\feat.exe 6 65

# 4) 整 bank dump（14 字节分块）
.\readtest.exe
```

出处：`re/firmware-report.md:168-197`。

> 附录命令均为只读探测；本规格未执行任何写寄存器/进 bootloader 的操作。
