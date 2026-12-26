# DH Audio Center GUI 设计规范（供 Rust + egui 复刻）

**来源**：本地抓取件 `C:\Users\c\Documents\Codex\2026-12-23\new-chat-5\work\rust_hub\ref_index.html`
（155,911 字节 / 2,341 行，`<title>DH Audio Center</title>`，`<html lang="zh-CN">`）与同目录 `ref_full.png`。
文中所有颜色、尺寸、字号、取值范围全部逐条取自该 HTML 的内联 CSS 与静态 DOM（`min` / `max` / `step` / `value` / `maxlength` 均已读过），没有推测值。
参考站后端 `127.0.0.1:8737` 在本次分析时已停止监听，因此全程离线，未重新抓取、未联网。

---

## 0. 一眼结论

- **一级导航 8 项**：概览 / 增强 / 均衡器 / 设备 / 配置档 / 参数库 / HUB 新能力 / 关于。
- **section 8 个**（`view-*`），另有 1 个嵌在「设备」页最前面的子面板 `#driverPanel`。
- 全站**只有浅色主题**：`prefers-color-scheme`、`data-theme`、`localStorage` 全部 0 命中，`theme` 仅出现在 `<meta name="theme-color" content="#f4f4f5">`，**没有主题切换按钮**。
- **主色不是橙色**。HTML 里有两层 `:root`：第一层是戴灵 HUB 原始橙色（`--accent:#ec7347`），紧跟的「BOSE 主题层」把它整体覆盖成单色 `#15171a`。页面上最终看到的一切黑/灰/白都来自第二层，**必须以第二层（生效值）为准**，第一层只作为历史备份列出。
- 强调色只用在**状态点、勾选后的开关、环形进度弧、折线、按钮实心底、表格行的极淡 hover 底色**上，没有任何大面积色块。

---

## 1. 设计 token 表

### 1.1 CSS 变量（第一层 = 原始；第二层 = BOSE 覆盖 = 最终生效）

| 变量 | 第一层（原始） | 第二层（生效） |
|---|---|---|
| `--bg` | `#fbfbfd` | `#f4f4f5` |
| `--panel` | `#ffffff` | `#ffffff` |
| `--panel-raised` | `#f5f5f7` | `#f7f7f9` |
| `--panel-soft` | `rgba(251, 251, 253, .82)` | `rgba(255, 255, 255, .86)` |
| `--text` | `#1d1d1f` | `#15171a` |
| `--muted` | `#6e6e73` | `#7b828d` |
| `--faint` | `#86868b` | `#a3a8b2` |
| `--accent` | `#ec7347` | `#15171a` |
| `--accent-strong` | `#d4622f` | `#000000` |
| `--accent-rgb` | `236, 115, 71` | `21, 23, 26` |
| `--accent-soft` | `rgba(236, 115, 71, .1)` | `#f2f2f4` |
| `--border` | `#d2d2d7` | `#e4e6ea` |
| `--border-soft` | `rgba(0, 0, 0, .08)` | `#eceef1` |
| `--shadow-card` | `0 8px 24px rgba(0, 0, 0, .05)` | `none` |
| `--shadow-lift` | `0 16px 48px rgba(0, 0, 0, .16)` | `none` |
| `--radius` | `18px` | `20px` |
| `--radius-sm` | `12px` | `14px` |
| `--radius-xs` | `8px` | `10px` |

> 生效后：卡片**没有边框、没有阴影**，靠 `#ffffff` 卡片浮在 `#f4f4f5` 底色上分层。
### 1.2 变量之外的硬编码颜色（全部逐条摘录）

| 用途 | 值 |
|---|---|
| `<meta name="theme-color">` | `#f4f4f5` |
| body 背景（第一层，渐变） | `linear-gradient(180deg, #ffffff 0%, var(--bg) 30%, var(--bg) 100%)` |
| body 背景（生效，纯色） | `var(--bg)` = `#f4f4f5` |
| 侧栏背景（生效） | `#ffffff`，右边框 `1px solid var(--border-soft)`，`backdrop-filter: none` |
| 顶栏背景（生效） | `rgba(255, 255, 255, .88)`，底边框 `1px solid var(--border-soft)` |
| 导航 hover 底色 | `#f7f7f9` |
| 导航 active 底色 | `#f2f2f4` |
| 导航 active 小圆点 | `var(--accent)`= `#15171a`，`box-shadow: 0 0 8px rgba(21,23,26,.6)` |
| 品牌方块 `/` 关于页 logo | `#f2f2f4` |
| 按钮 `.button` 内描边 | `box-shadow: 0 0 0 1px #eceef1 inset`；hover 变 `0 0 0 1px #e4e6ea inset`，底色 `#f2f2f4` |
| 实心按钮 `.btn` | 底色 `#15171a`，hover `#000000`，文字 `#fff` |
| 顶栏设备图标块 `/` 连接胶囊底色 | `#f2f2f4` |
| 开关轨道（关） | `#e9ebef` |
| 开关轨道（开） | `#15171a`；把手 `#fff` + `0 1px 3px rgba(0,0,0,.25)` |
| 环形盘轨道弧 | `#f0f2f4` |
| 环形盘进度弧 | `var(--text)` = `#15171a` |
| EQ 零线 | `#eceef1`，虚线 `4 4` |
| EQ 折线 | `var(--text)`，`stroke-width: 2.5`，圆头圆角 |
| EQ 填充区 | `rgba(21, 23, 26, .12)` |
| 表格表头底色（生效） | `#ffffff` |
| 表格行 hover | `#f7f7f9` |
| 预设条 `.eq-preset-item` 底色 `/` 选中 | `#f7f7f9` / `#ffffff` + `0 0 0 1.5px #15171a inset` |
| 厂商 EQ 按钮 `.eq-vendor-btn` | `#f7f7f9`，hover `#f2f2f4` + `0 0 0 1px #e4e6ea inset` |
| 效果模块卡 `.mod-card` / 开启 | `#f7f7f9` / `#ffffff` + `0 0 0 1.5px #15171a inset` |
| 峰值条轨道 `.di-peak` | `#f2f2f4` |
| 告警卡 `.stat-card.is-alert` | 底色 `#fff3f2` |
| 警告徽标 `.badge-warn` | 文字 `#b5760f`，底 `rgba(230,162,60,.12)`，边 `rgba(230,162,60,.35)` |
| 危险徽标 `.badge-danger` | 文字 `#c0392b`，底 `rgba(245,108,108,.12)`，边 `rgba(245,108,108,.35)` |
| toast 阴影 | `0 12px 32px -14px rgba(20,24,32,.28)` |
| LED 色块 hover 阴影 | `0 8px 20px -10px rgba(20,24,32,.55)` |
| 滚动条 | 宽/高 `9px`，thumb `var(--border)`=`#e4e6ea`，圆角 `999px`，轨道透明 |
| 键盘焦点环 | `outline: 2px solid rgba(21,23,26,.7)`，`outline-offset: 2px`（开关为 `3px`） |
### 1.3 圆角 / 阴影 / 描边速查

| 元素 | 圆角 | 边框 / 阴影 |
|---|---|---|
| 卡片 `.panel` | `20px` | 无 |
| 统计卡 `.stat-card` | `20px` | 无 |
| 控制卡 `.control-card` / `.device-card` / `.info-card` / `.section-panel` | `20px` | 无 |
| 预设卡 `.preset-card` / `.preset-item` | `14px` | `0 0 0 1px #eceef1 inset` |
| 小卡 `.vs-card`、`.hub-item`、`.eq-preset-item` | `12px` | 无 / `1px solid #eceef1` |
| 导航项 `.nav-button` | `12px` | 无 |
| 侧栏状态块 `.side-status` | `14px` | `1px solid #eceef1` |
| 品牌方块 `.brand-mark` | `12px` | 无 |
| 顶栏设备图标 | `10px` | `1px solid #eceef1` |
| 按钮 `.button` / `.btn` / `.form-input` / 分段容器 | `9999px`（胶囊） | `.button` 用 inset 1px 环 |
| 开关 | `999px` | 无 |
| 徽标 `.badge` | `9999px` | 无 |
| 表格内 number/text 输入 `.mod-input` | `6px` | `1px solid #e4e6ea` |
| 下拉 `.vs-select` / `.rule-input` | `8px` | `1px solid #e4e6ea` |
| toast | `14px` | 见 1.2 |

### 1.4 字号 / 字重 / 行高 / 字距

| 角色 | 生效值 |
|---|---|
| body 基准 | `font: 14px/1.55`，`letter-spacing: -.005em` |
| `h1` 页标题 | `25px` / `600` / `letter-spacing: -.02em`（第一层为 `27px` / `-.4px`） |
| `h2` 卡片标题 | `15px` / `600` |
| `h3` 小节标题 | `13px` / `600` |
| `.eyebrow` 眉标 | `10px` / `600` / `letter-spacing: .3em` / 大写 / 颜色 `--faint` |
| `.page-heading p`、`.muted` | `12px` / `--muted` |
| `.panel-head p` | `11px` / `--muted` |
| `.nav-label` | `10px` / `600` / `letter-spacing: 1.4px` / 大写 / `--faint` |
| `.brand-name` | `15px` / `600` |
| `.brand-meta` | `10px` / `letter-spacing: .16em` / 大写 / `--faint` |
| `.nav-button` 文字 | 继承 `14px`；active 时 `font-weight: 600` |
| `.spec-label` / `.stat-label` / `.chart-label` | `10px` / `11px` / `10px`，`letter-spacing: .6px`，大写，`--faint` |
| `.spec-value` | `14px` / `600` |
| `.stat-value` | `20px` / `600` / `tabular-nums` |
| `.dial-value strong` | `34px` / `300` / `letter-spacing: -.045em` / `tabular-nums` |
| `.dial-value span` | `11px` / `--faint` / `letter-spacing: .1em` |
| `.dial-value small` | `10px` / `--faint` |
| `.intensity-value` | `34px` / `600` / `-.5px` / `tabular-nums` |
| `.intensity-factor` | `11px` / `--faint` |
| `.badge` | `10.5px` / `550` / `letter-spacing: .02em` |
| `.btn` | `13px` / `500` |
| `.button` | `12px` / `500` |
| `.button-sm` | `11.5px` |
| `.segment` | `12px` |
| `.switch-copy strong` / `span`、`small` | `14px`/`600`、`11px`/`--muted` |
| `.hint` / `.intensity-note` | `11px` / `--muted` |
| `.drc-disclaimer` | `10px` / `opacity: .8` |
| `.eq-band-freq` | `10px` / `--faint` |
| `.eq-preset-name` | `12.5px` / `600` |
| `.eq-preset-bands` | `10.5px` / `--faint` |
| `.eq-vendor-btn` | `11.5px`；`small` `10px` |
| `.vs-label` / `.vs-value` / `.vs-chip` | `10px` 大写 / `15px`/`600` / `11px` |
| `.mod-name` / `.mod-key` / `.mod-input` | `13px`/`600`、`11px`/`--muted`、`12px` |
| `.hub-item strong` / `.hub-note` / `.hub-evidence` | `12.5px` / `11px` / `10.5px` |
| `.detail-row dt`、`dd` | `12px`、`12px`/`550` |
| `.plain-list` | `12px`，`padding-left: 18px` |
| `.toast-body strong` / `span` | `12px`/`600`、`11px`/`--muted` |

### 1.5 布局尺寸常量

| 项 | 值 |
|---|---|
| `.app-shell` 栅格 | `grid-template-columns: 248px minmax(0, 1fr)` |
| 侧栏 | `width: 248px`，`padding: 26px 18px 18px`，`height: 100vh`，sticky |
| 顶栏 | `height: 56px`，`padding: 0 32px`，`gap: 20px` |
| 内容区 | `width: min(1280px, 100%)`，`margin: 0 auto`，`padding: 30px 32px 64px` |
| 页头 | `margin-bottom: 22px`，`gap: 20px`，`align-items: flex-end` |
---

## 2. 字体栈与 Windows 映射

### 2.1 原文栈

```css
/* 生效（BOSE 层） */
body { font-family: "Inter", "Segoe UI", "PingFang SC", "Microsoft YaHei",
        system-ui, -apple-system, sans-serif; letter-spacing: -.005em; }

/* 第一层（历史） */
body { font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro SC",
        "PingFang SC", "Helvetica Neue", "Microsoft YaHei", sans-serif; }

/* 等宽标记 .mono（附带 font-variant-numeric: tabular-nums） */
.mono { font-family: "SF Mono", "Cascadia Code", Consolas, monospace;
        font-variant-numeric: tabular-nums; }

/* 预设序号 */
.preset-index { font: 600 10px/1 ui-monospace, monospace; letter-spacing: .08em; }

/* 原生控件继承 */
button, input { font: inherit; }
```

### 2.2 Windows 上的实际落地映射（本机已确认文件存在）

| 用途 | 首选文件 | 备选 | 说明 |
|---|---|---|---|
| 西文 + 拉丁数字正文 | `C:\Windows\Fonts\segoeui.ttf` | `segoeuisl.ttf`（Semilight） | 对应栈里的 `"Segoe UI"`；`system-ui` 在 Windows 上解析到同一字体 |
| 600 / 700 字重 | `C:\Windows\Fonts\seguisb.ttf`（Semibold） / `segoeuib.ttf`（Bold） | — | egui 若只注册单文件，用 `seguisb.ttf` 配 `FontTweak` |
| **中文正文** | `C:\Windows\Fonts\msyh.ttc`（微软雅黑，TTC 索引 0 = Regular） | `C:\Windows\Fonts\Deng.ttf`（等线，单 TTF，无需索引） | `"PingFang SC"` 在 Windows 不存在，必须落到 `"Microsoft YaHei"`；若字体加载器不支持 TTC，直接用 `Deng.ttf` |
| 中文粗体 | `C:\Windows\Fonts\msyhbd.ttc`（TTC 索引 0） | `Dengb.ttf` | 对应 `h1..h3` / `600` |
| 中文细体（`h1` 300、`.dial-value` 300） | `C:\Windows\Fonts\msyhl.ttc` | 退化为 Regular | 见 5.6 与 1.4 |
| **数字 / 等宽** | `C:\Windows\Fonts\CascadiaMono.ttf` | `C:\Windows\Fonts\consola.ttf`（Consolas） | 对应 `"Cascadia Code"` / `Consolas`；参考站的 `tabular-nums` 效果用等宽字体最省事 |
| emoji / 缺字兜底 | `C:\Windows\Fonts\seguiemj.ttf` | — | 仅为防漏字 |

**中文正文与数字的分工**：正文段落、导航、标题用 `msyh.ttc`（中文）+ `segoeui.ttf`（西文）的**混合栈**；所有会跳动的数字——增益百分比、`×1.00` 倍率、采样率、声道数、回调耗时 `μs`、峰值 `%`、EQ 数值、表格里的版本号——走 `CascadiaMono.ttf`（或 `consola.ttf`）。参考站靠 `font-variant-numeric: tabular-nums` 达到不跳动，egui 没有这个开关，所以直接用等宽字体代替。

---

## 3. 页面信息架构（新版 GUI 的骨架）

### 3.1 外壳三层

```
.app-shell (grid 248px | 1fr)
├─ aside.sidebar          → .brand（logo 方块 + 名称 + 副标） / nav.nav（8 项） / .sidebar-footer（状态块）
└─ div.workspace
   ├─ header.topbar       → 设备图标 + 「当前设备」标签 + 设备名 + 连接胶囊 + 语言下拉（margin-left:auto）
   └─ main.content        → 8 个 section.view，同一时刻只显示 1 个
div.toast-stack           → 固定 right:24px / bottom:24px，z-index 60
```

### 3.2 一级导航（8 项，按 DOM 顺序）

| # | 标签原文 | `data-view` | section id | 图标 symbol |
|---|---|---|---|---|
| 0 | *分组标签*：`控制台` | — | — | — |
| 1 | 概览 | `overview` | `view-overview` | `#i-grid` |
| 2 | 增强 | `enhance` | `view-enhance` | `#i-sliders` |
| 3 | 均衡器 | `equalizer` | `view-equalizer` | `#i-eq` |
| 4 | 设备 | `devices` | `view-devices` | `#i-headphones` |
| 5 | 配置档 | `profiles` | `view-profiles` | `#i-archive` |
| 6 | 参数库 | `catalog` | `view-catalog` | `#i-eq`（与均衡器复用） |
| 7 | HUB 新能力 | `hubnew` | `view-hubnew` | `#i-sliders`（与增强复用） |
| 8 | 关于 | `about` | `view-about` | `#i-info` |

图标集共 13 个 symbol，全部 `viewBox="0 0 24 24"`、`stroke-width: 1.8`、`stroke-linecap/linejoin: round`、`fill: none`：
`i-wave`（品牌）、`i-grid`、`i-sliders`、`i-eq`、`i-headphones`、`i-info`、`i-archive`、`i-activity`、`i-shield`、`i-timer`、`i-refresh`、`i-arrow`、`i-alert`。
### 3.3 每个 section 的卡片（严格按页面出现顺序）

#### ① 概览 `#view-overview`
1. `.page-heading`：眉标 `SYSTEM OVERVIEW` → `h1 概览` → 副标 `耳机输出链路、实时增益与运行健康度。` → 右侧徽标 `本地服务`（带状态点）
2. `.overview-grid`（两栏 `1.15fr / 1fr`，间距 20px）
   - 左：`.panel.gain-hero` ——「OUTPUT GAIN / **当前强度** / 实时作用于耳机输出，100% 为基准电平。」+ 三枚徽标（`增强中`、`— kHz`、`— ch`）+ **156×156 环形盘**（中心 `75.0` + `%` + 状态小字）
   - 右：`.overview-side`（纵向两卡）
     - `.panel.device-card`：设备头像 → 设备名 → `等待后端状态` → 状态行 `设备未连接` → `.device-specs` 四格：`采样率 / 声道 / 爆音抑制 / 均衡器`
     - `.stats-grid`（两列，间距 14px）：`音频回调`、`故障计数`、`最大回调耗时`（第三张自动换行成单列左对齐）
3. `.panel.section-panel` ——「**预设方案** / 一键写入增益、爆音抑制与均衡器参数。」+ 徽标 `POST /api/preset` + `.preset-grid`（4 张预设卡：序号 `P01..P04` + 名称 `均衡 / 脚步 / 夜间 / 7.1定位` + 参数摘要）

#### ② 增强 `#view-enhance`
眉标 `ENHANCEMENT`，`h1 增强`，副标 `调整强度、爆音抑制与原始音频旁路。`，徽标 `实时预览 · 松手写入`。
`.enhance-grid`（`repeat(auto-fit, minmax(280px, 1fr))`，间距 20px）三卡：
1. `.panel.intensity-card` ——「**输出强度** / 0–200%，以 0.5% 为步进。」+ 徽标（状态）→ 大数字 + `%` + `×0.75` → 滑块 → 刻度 `0 / 50 / 100 / 150 / 200` → 说明条
2. `.panel.control-card` ——「**爆音抑制** / 限制瞬态峰值，减少削波破音。」+ 徽标 → 开关行（`启用压缩保护` / `动态范围控制 DRC`）→ 四段胶囊 `模式 1..4` → 两行 hint → 免责小字
3. `.panel.control-card` ——「**恢复原音** / 旁路全部增强处理。」+ 徽标 `未启用` → 开关行（`音频旁路` / `直接输出 APO 处理前的原声`）→ `当前：增强链路已开启` → hint

#### ③ 均衡器 `#view-equalizer`
眉标 `10-BAND EQUALIZER`，`h1 均衡器`，副标 `每段 −6 dB 至 +6 dB，松手后写入后端。`，徽标 `63 Hz — 16 kHz`。
1. `.panel.eq-toolbar`：开关 `启用 EQ` + 副文 `关闭时保留曲线参数`；右：徽标 `未启用` + 按钮 `全部归零`
2. `.panel.eq-panel`：
   - `.eq-chart-wrap`：`频率响应` + 右侧 `平坦曲线` + SVG 曲线（`viewBox 0 0 900 150`，`preserveAspectRatio="none"`）
   - `.eq-bands-scroll` → `.eq-bands`：**10 个 `.eq-band`**（宽 96px）：`63 Hz / 125 Hz / 250 Hz / 500 Hz / 1k Hz / 2k Hz / 4k Hz / 6k Hz / 8k Hz / 16k Hz`，每格 = 频率标签 + 竖向滑块 + 数字框 + `dB`
3. `.panel.eq-preset-panel` ——「**EQ 预设** / 保存当前 10 段曲线；同名保存直接覆盖，删除即移除本机文件。」+ 徽标 `0 个`
   - `原厂 12 组 EQ` + 徽标 → `.eq-vendor-grid`（12 个厂商预设按钮）
   - 表单行：输入框 `预设名称，例如「脚步增强」` + `保存当前` + `刷新`
   - `.eq-preset-list`（已存预设行：名称 + 10 段摘要 + 应用/删除）+ 脚注 `GET /api/eqpreset`

#### ④ 设备 `#view-devices`（**注意：第一个是子面板，在页头之前**）
0. `#driverPanel`（`<section class="panel">`）——「**驱动与声道** / 本机驱动版本 / 官网最新版本 / 端点声道能力。」+ 徽标 → 四格 `本机驱动 / 官网最新 / 当前声道 / 7.1 定位` → 按钮 `应用「7.1 定位」预设` + 幽灵按钮 `重新检查`
1. `.page-heading`：`AUDIO DEVICES` / `设备` / `检查 Windows 输出终点与目标格式。` / 按钮 `刷新列表`
2. `.panel.device-panel` ——「**输出设备** / 要求：48 kHz 采样率，2 / 6 / 8 声道均可（8 声道 = 7.1，可做全向定位）。」→ 表格 6 列（见 4.5）→ 脚注 `GET /api/devices` + `目标格式：48,000 Hz / 2 ch`
3. `.panel.controls-panel` ——「**端点控制** / Windows Core Audio 直控：默认设备、音量、静音、启用/禁用。禁用需管理员。」+ 按钮 `刷新端点` → 表格 6 列 → 脚注 `GET /api/endpoint` + `IAudioEndpointVolume + IPolicyConfig`
4. `.panel.controls-panel` ——「**端点列表显示与排序** / 读写厂商 EndpointListOrder / EndpointListShow，保存前自动备份。」+ 按钮 `重新读取` → 表格 3 列（端点/显示/顺序）→ 按钮 `保存显隐与排序` + 脚注 `GET/POST /api/endpointlist`
5. `.panel.controls-panel` ——「**固件更新（只读校验）** / 检测官方版本、校验 .bin/.fot 四要素与哈希；刷写仍由官方 HUB 完成。」+ 徽标 → 四格 `官方 HUB / 官网最新 / 电量门槛 / 本应用刷写` → 表单行（路径输入 + `校验文件` + `下载官方 HUB`）→ `.spec-grid#fwGrid`（动态四要素）→ 脚注
6. `.panel.controls-panel` ——「**装置设置及信息** / 装置格式、左右平衡、峰值表与 USB 固件版本（只读查询）。」+ 徽标 → 四格 `USB 设备 / USB 固件版本 / 当前混合格式 / IsFormatSupported` → `.di-meter-row`（`左右平衡` 滑块 + 数值 + `实时峰值` 条 + `%`）→ 脚注
#### ⑤ 配置档 `#view-profiles`
眉标 `PROFILES & AUTOMATION`，`h1 配置档`，副标 `保存当前全部参数、导入导出，并按前台游戏自动切换。`，徽标。
1. `.panel` ——「**自定义配置档** / 快照当前档位的播放 + 录音全部键值，以及增益 / DRC / EQ。」
   - 表单行：名称输入（`配置档名称，例如「夜间 FPS」`）+ `保存当前` + `导入 JSON`（`<label for="profFile">`）+ 隐藏 `input[type=file]`
   - 表格 5 列：`名称 / 来源档位 / 参数 / 保存时间 / 操作` + 脚注 `GET /api/userprofile`
2. `.panel.controls-panel` ——「**串联游戏自动切换** / 前台进程命中规则时，自动应用对应预设。配置保存在本机，不改厂商 AutoSwitches.json。」+ 开关 `启用`
   - `#autoRules`（规则行 = 进程名输入 + 预设下拉 + 删除按钮）
   - 按钮 `添加规则` + `保存规则` + 徽标 `前台 —` + 脚注 `GET /api/autoswitch`

#### ⑥ 参数库 `#view-catalog`
眉标 `VENDOR PARAMETERS`，`h1 参数库`，副标 `从厂商配置静态提取：3 套场景档位、12 组均衡预设、30 个模块实现矩阵。`，按钮 `重新读取`。
1. `.panel` ——「**场景档位** / 「应用」= 写入厂商存储（免管理员，厂商 APO 直接生效）+ 尝试写 APO（需管理员）。」+ 徽标 → 表格 5 列 `档位 / EQ（30Hz→16kHz）/ 虚拟扬声器 / 环绕扩增 / 操作` + 脚注 `GET /api/catalog`
2. `.panel` ——「**模块矩阵** / rewrite = 本应用重写 / reuse_public_api = 复用公开接口 / not_possible = 只能驱动厂商 SDK。」+ 徽标 `—` → `.spec-grid#catModules`（30 项）
3. `.panel` ——「**厂商效果存储** / 读写厂商程序与 APO 之间的活合约面 `C:\ProgramData\SOMIC\DAILING`，写入前自动备份。」
   - `.vs-grid` 三张 `.vs-card`：`当前档位 / 端点文件 / Profiles 哈希`
   - `.vs-bars`（每段：频率 + 数值 + 6px 圆角条）
   - `.vs-actions`：下拉 `目标档位` + 按钮 `当前 EQ → 厂商存储` + 幽灵按钮 `厂商档位 → 当前 EQ`
   - 脚注 `GET /api/vendor · POST /api/vendor/eq_sync`
4. `.panel` ——「**厂商参数直写** / 常规参数请走「效果模块」白名单；此处仅用于审阅或写入已知厂商键，写前自动备份且不做 scope 隔离。」
   - 表单行：下拉 `目标档位` + `读取厂商参数` + `切换当前档位`
   - 表格 4 列：`厂商键 / 播放端值 / 录音端值 / 新值（高级直写）`
   - 表单行：键名输入（`已知键名，例如 EqBnad1（不校验 scope）`）+ 数值输入（`整数值`）+ `写入单键`
   - 脚注 `GET /api/vendor · POST /api/vendor/prop · POST /api/vendor/profile`
5. `.panel` ——「**效果模块** / 19 个可写模块直接写厂商存储（自动备份）：含麦克风降噪、HD 降噪、AI 降噪（录音）；LED 与固件走 HID，只读。」+ 徽标 → `.mod-grid#modGrid`（每卡：模块名 + 播放/录音徽标 + 若干 `mod-row` + `写入` 按钮）
6. `.panel` ——「**HUB 1.0.20 新功能** / 只在戴灵 HUB 新版里出现的能力；本应用能等价覆盖的已接，其余标注 HUB 独占并给出证据。」+ `.hub-list#hubList`
7. `.panel` ——「**LED 灯效色表** / 厂商插值色表 `LEDColorArrayConfig.json`，共 128 项；实际下发走厂商 HID 报文（ledKeys / LedMode）。」+ 徽标 `128 色 · 只读` → `.led-grid#ledGrid` + `.led-modes#ledModes`

#### ⑦ HUB 新能力 `#view-hubnew`
眉标 `HUB NEW · LOCAL MIGRATION`，`h1 HUB 新能力（本地迁移）`，副标 `只读 HID→端点映射、本地 5 步听感校准向导与离线 ASR 适配骨架；不运行官方 HUB、不写 HID、不上传云端。`
1. `.panel` ——「**HID → CoreAudio 端点只读映射** / GET /api/hid/endpoints · SetupAPI 枚举 + ContainerID / hidLoc / VID_%04X&PID_%04X 关联，只读、不写 HID。」+ 徽标 → `.detail-row`（`匹配结果`）+ 列表 + 脚注
2. `.panel` ——「**本地 5 步听感校准向导** / 本地替代算法，非厂商 AI_EQ · GET/POST /api/eqwizard · 输出 10 段 [-6,+6] dB 建议值。」+ 强调徽标 `本地替代算法` → 边界说明段 + 5 步列表 + 结果行
3. `.panel` ——「**离线 ASR 适配骨架** / GET /api/asr/status · 只读检查 `D:\DAILING` HUB 缓存 ONNX 模型与公开 Sherpa-onnx C ABI 证据。」+ 徽标 → `.detail-row`（`缓存模型`）+ 列表 + 脚注

#### ⑧ 关于 `#view-about`
眉标 `ABOUT`，`h1 关于`，副标 `本地耳机声音增强控制台。`
1. `.panel.about-hero`：52×52 logo（`#i-wave`）+ `h2 DH Audio Center` + 徽标 `v0.2.0` + 说明段 `面向 Windows 的轻量耳机增强前端，所有处理均由本地服务驱动。`
2. `.about-grid`（`minmax(280px,1fr)`，间距 20px）两张 `.info-card`
   - 「**运行信息**」`dl.detail-list` 6 行：`版本 0.2.0` / `声音依赖 SpectralAudio APO + 厂商存储` / `已接模块 19 个 / 67 参数` / `端点控制 Core Audio（默认 / 音量 / 静音 / 启用）` / `开源许可 MIT` / `本地后端 127.0.0.1:8737`
   - 「**设计边界**」：`不注入游戏进程。` + `只通过 Windows APO 音频链路处理耳机输出。` + 三条列表 `无需内核驱动` / `不读取游戏内存或画面` / `配置与状态保存在本机`
---

## 4. 每个 section 的控件清单（标签原文 + 类型 + 范围）

### 4.1 静态 `<input>` 契约（DOM 原文读出的全部属性）

| 所在页 | id | 类型 | min | max | step | value | 其他 |
|---|---|---|---|---|---|---|---|
| 增强 | `gainRange` | `range` | `0` | `200` | `0.5` | `75` | `aria-label="输出强度百分比"` |
| 增强 | `drcEnabled` | `checkbox` | — | — | — | — | 开关轨道 46×26 |
| 增强 | `bypassToggle` | `checkbox` | — | — | — | — | 开关轨道 46×26 |
| 均衡器 | `eqEnabled` | `checkbox` | — | — | — | — | — |
| 均衡器 | `eqPresetName` | `text` | — | — | — | — | `maxlength="32"`，placeholder `预设名称，例如「脚步增强」` |
| 均衡器（动态 10×） | `.eq-slider[i]` | `range` | `-6` | `6` | `0.5` | `0` | 每段一个 |
| 均衡器（动态 10×） | `.eq-number input[i]` | `number` | `-6` | `6` | `0.5` | `0.0` | 宽 58px |
| 设备 | `diBalance` | `range` | `-100` | `100` | `5` | `0` | `aria-label="左右平衡"` |
| 设备 | `fwPath` | `text` | — | — | — | — | placeholder `固件文件绝对路径，例如 D:\firmware.bin` |
| 配置档 | `profName` | `text` | — | — | — | — | `maxlength="48"`，placeholder `配置档名称，例如「夜间 FPS」` |
| 配置档 | `profFile` | `file` | — | — | — | — | `accept="application/json,.json"`，`hidden` |
| 配置档（动态） | `.rule-input` / `.rule-select` | text / select | — | — | — | — | 规则行 |
| 参数库 | `vpKey` | `text` | — | — | — | — | placeholder `已知键名，例如 EqBnad1（不校验 scope）` |
| 参数库 | `vpVal` | `number` | — | — | `1` | — | placeholder `整数值` |
| 参数库（动态 19×） | `.mod-input` | `number` | 由 `/api/modules` 下发 | 同左 | — | 当前值 | 控件模型见 `/api/modules`：`type` 为 `switch` 或 `number`，附 `key` / `label` / `min` / `max` |
| 顶栏 | `langSelect` | `select` | — | — | — | — | 选项由 `/api/i18n` 的 `languages` + `displayNames` 生成，`max-width:150px` |
| 参数库 | `vsProfile` / `vpProfile` | `select` | — | — | — | — | 目标档位 |

### 4.2 开关（checkbox，视觉为 46×26 胶囊）

| 页 | 标签原文（主 / 副） | 变更后的动作 |
|---|---|---|
| 增强 | `启用压缩保护` / `动态范围控制 DRC` | `POST /api/drc {enabled, mode}` |
| 增强 | `音频旁路` / `直接输出 APO 处理前的原声` | `POST /api/bypass {enabled}` |
| 均衡器 | `启用 EQ` / `关闭时保留曲线参数` | `POST /api/eq {enabled, bands}` |
| 配置档 | `启用`（自动切换） | 随 `保存规则` 一起 `POST /api/autoswitch` |
| 参数库 | 每个模块内 `开` | 收集到该模块 `values`，点 `写入` 时提交 |

### 4.3 分段控件（胶囊单选，`role="radio"`）

| 页 | 容器 | 选项原文 | 取值 | 默认 |
|---|---|---|---|---|
| 增强 | `#drcModes`（`aria-label="爆音抑制模式"`） | `模式 1` / `模式 2` / `模式 3` / `模式 4` | `data-mode="1..4"` | `模式 1` 带 `.active` 且 `aria-checked="true"` |

hover / 选中差异：容器底 `#f7f7f9`、内边距 3px；选中项底 `#ffffff`、文字 `--accent-strong`=`#000000`、`box-shadow: var(--shadow-card)`（生效为 `none`，所以视觉差异只有白底 + 黑字）；未选中项透明底 + `--muted` 文字。
### 4.4 按钮清单（按页列出，图标取自 13 个 symbol）

| 页 | 按钮文字 | class | id | 图标 |
|---|---|---|---|---|
| 概览 | *无按钮，只有 4 张可点预设卡 `.preset-card`* | `.preset-card` | — | `i-arrow` |
| 均衡器 | `全部归零` | `.button` | `eqReset` | `i-refresh` |
| 均衡器 | `保存当前` / `刷新` | `.button` | `eqPresetSave` / `eqPresetRefresh` | — |
| 设备 | `应用「7.1 定位」预设` | `.btn` | `btnSurroundPreset` | — |
| 设备 | `重新检查` | `.btn.btn-ghost` | `btnCheckDriver` | — |
| 设备 | `刷新列表` | `.button` | `deviceRefresh` | `i-refresh` |
| 设备 | `刷新端点` | `.button` | `epRefresh` | `i-refresh` |
| 设备 | `重新读取`（端点排序） | `.button` | `elRefresh` | `i-refresh` |
| 设备 | `保存显隐与排序` | `.button` | `elSave` | — |
| 设备 | `校验文件` | `.button` | `fwInspect` | — |
| 设备 | `下载官方 HUB`（`<a class="button">`，`target="_blank"`） | `.button` | `fwDownload` | — |
| 配置档 | `保存当前` / `导入 JSON` / `添加规则` / `保存规则` | `.button` | `profSave` / `profFile` / `autoAdd` / `autoSave` | — |
| 参数库 | `重新读取` | `.button` | `catRefresh` | `i-refresh` |
| 参数库 | `当前 EQ → 厂商存储` / `厂商档位 → 当前 EQ` | `.button` / `.btn.btn-ghost` | `vsWrite` / `vsApply` | `i-arrow`（仅前者） |
| 参数库 | `读取厂商参数` / `切换当前档位` / `写入单键` | `.button` | `vpRefresh` / `vpSetProfile` / `vpWrite` | — |
| 参数库 | 每模块 `写入` | `.mod-write` | `[data-write]` | — |
| 表格内 | `设为默认` / `静音` / `启用` / `禁用` / `应用` / `删除` | `.button.button-sm` | 动态 | — |
| toast | `×`（`aria-label="关闭提示"`） | `.toast-close` | — | — |

### 4.5 表格列定义（表头原文，全部 `text-transform: uppercase`）

| 表 | 列 |
|---|---|
| 输出设备 | `设备 / 默认 / 采样率 / 声道 / 系统音效 / 格式结论`（6 列） |
| 端点控制 | `端点 / 状态 / 默认 / 音量 / 静音 / 操作`（6 列） |
| 端点排序 | `端点 / 显示 / 顺序`（3 列） |
| 自定义配置档 | `名称 / 来源档位 / 参数 / 保存时间 / 操作`（5 列） |
| 场景档位 | `档位 / EQ（30Hz→16kHz）/ 虚拟扬声器 / 环绕扩增 / 操作`（5 列） |
| 厂商参数直写 | `厂商键 / 播放端值 / 录音端值 / 新值（高级直写）`（4 列） |

---

## 5. 关键组件的像素级规格

### 5.1 卡片

| 属性 | 值 |
|---|---|
| 圆角 | `20px`（`--radius`） |
| 内边距 | 页头 `.panel-head` = `20px 22px`；主体 `.panel-body` = `20px 22px`；整卡式 `.control-card`/`.intensity-card`/`.device-card`/`.info-card`/`.section-panel`/`.eq-panel` = `20px 22px` |
| 卡片间距 | `.overview-grid`/`.enhance-grid`/`.about-grid` = `20px`；`.stats-grid` = `14px`；`.spec-grid`/`.preset-grid`/`.vs-grid` = `12px`；`.mod-grid` = `14px`；`.eq-preset-list` = `8px` |
| 描边 / 阴影 | 无（生效层 `border:none; box-shadow:none`） |
| 卡内分隔线 | `1px solid #eceef1`（`.panel-head` 底边、`.detail-row` 底边） |
| 统计卡 | `padding: 16px 18px`，`min-height: 96px`，两列 |
| 图标方块 | `.stat-icon` 30×30 / 圆角 10px / `margin-bottom: 10px`（底色 `#f2f2f4`） |

### 5.2 导航

| 属性 | 值 |
|---|---|
| 侧栏宽 | `248px`，`padding: 26px 18px 18px`，右边框 `1px #eceef1` |
| 品牌区 | `.brand`：`gap: 11px`，`padding: 0 8px 26px`；`.brand-mark` 40×40 / 圆角 12px；`brand-name` 15px/600；`brand-meta` 10px 大写 `.16em` |
| 分组标签 | `.nav-label`：`padding: 0 12px 8px`，10px/600，`letter-spacing: 1.4px`，大写，`#a3a8b2` |
| 导航项 | `.nav-button`：`padding: 10px 12px`，`gap: 11px`，`border-radius: 12px`，图标 17×17，无边框。**尺寸 211 × 41.7px**（248 侧栏 − 左右各 18 内边距 − 1px 右边框 = 211；高度 = 14px 字 × 1.55 行高 21.7 + 上下各 10px） |
| 组内间距 | `.nav` = `gap: 4px` |
| hover | 底色 `#f7f7f9`，文字 `#15171a`（`transition: .16s`） |
| active | 底色 `#f2f2f4` + 文字 `#15171a` + `font-weight: 600`；右侧 5×5px 圆点（`right: 10px`，`background:#15171a`，`box-shadow: 0 0 8px rgba(21,23,26,.6)`） |
| 状态块 | `.side-status`：`padding: 11px 12px`，圆角 14px，底 `rgba(255,255,255,.7)`，边 `1px #eceef1`；状态点 7×7；`small` 10px、`padding-left: 15px`；外框 `.sidebar-footer` `padding-top: 18px` |

### 5.3 顶栏

| 属性 | 值 |
|---|---|
| 高度 | `56px`，`padding: 0 32px`，`gap: 20px`，底边 `1px #eceef1`，`backdrop-filter: blur(20px) saturate(140%)` |
| 设备图标 | 34×34 / 圆角 10px / 底 `#f2f2f4` |
| 标签 `当前设备` | 10px，`letter-spacing: .8px`，`#a3a8b2`，`margin-bottom: 1px` |
| 设备名 | 13px/600，`max-width: 34vw`，超长省略号 |
| 连接胶囊 | `padding: 5px 10px`，圆角 999px，11px，`margin-left: 8px`，底 `#f2f2f4`；在线时文字 `#15171a` |
| 语言下拉 | 复用 `.vs-select`（`padding: 8px 12px`、圆角 8px、13px），行内 `margin-left:auto; max-width:150px` |
### 5.4 滑块

| 属性 | 值 |
|---|---|
| 轨道高度 | 参考站**没有自定义轨道高度**：`input[type=range]` 走浏览器原生渲染，只设 `accent-color: var(--accent)`（生效 `#15171a`）与 `width: 100%`；`.gain-slider` 额外 `margin-top: 14px` |
| 把手 | 原生把手，无自定义尺寸（浏览器默认，视觉约 14–16px） |
| 刻度行 | `.slider-scale`：`margin-top: 6px`，`justify-content: space-between`，10px，`#a3a8b2`，5 个刻度 `0 / 50 / 100 / 150 / 200` |
| EQ 竖向滑块 | `.eq-slider`：`width: 100%`，`accent-color: var(--accent)`，位于 96px 宽卡片内 |
| 峰值 / 进度条 | `.di-peak` 180×8px，圆角 9999px，底 `#f2f2f4`；`.di-peak-fill` `transition: width .12s linear`。`.vs-bar-track` 高 6px、圆角 9999px |

> 参考站把滑块样式交给了浏览器，**没有可抄的像素值**。egui 侧按与开关同族的规格自绘：轨道 6px / 圆角 999 / 把手 20px 圆 / 白底 + `1px #e4e6ea` 边 + `0 1px 3px rgba(0,0,0,.25)`。

### 5.5 开关

| 属性 | 值 |
|---|---|
| 尺寸 | `46 × 26`，圆角 `999px` |
| 关 | 轨道 `#e9ebef` |
| 开 | 轨道 `#15171a` |
| 把手 | `20 × 20` 圆，`#fff`，`top: 3px; left: 3px`，`box-shadow: 0 1px 3px rgba(0,0,0,.25)` |
| 过渡 | 轨道 `background .2s ease`；把手 `transform .22s ease`，开时 `translateX(20px)` |
| 焦点环 | `outline: 2px solid rgba(21,23,26,.7)`，`outline-offset: 3px` |
| 行布局 | `.switch-row`：两端对齐，`gap: 14px`；主行 14px/600，副行 11px `--muted` |

### 5.6 环形增益盘

| 属性 | 值 |
|---|---|
| 外框 | `156 × 156`，`display: grid; place-items: center` |
| 弧 | 圆心 `(80,80)`，半径 `62`，`stroke-width: 16`，`pathLength="100"` |
| 轨道 | `stroke: #f0f2f4` |
| 进度 | `stroke: #15171a`，`stroke-linecap: round`，`dasharray: 100`，`dashoffset = 100 - ratio*100`（`ratio = value/200`），`transition: .4s` |
| 起点 / 方向 | SVG `<circle>` 默认从 3 点方向起、顺时针增长（`dashoffset 62.5` 对应截图 `75.0`，即 37.5% 弧长） |
| 中心文字 | 数字 `34px/300/-.045em` + `%`（11px）+ 状态小字（10px） |
| 状态阈值 | `0`→`原始`；`<50`→`轻度`；`<100`→`标准`；`<=150`→`强`；`>150`→`极限` |

### 5.7 EQ 曲线图

| 属性 | 值 |
|---|---|
| 画布 | `viewBox 0 0 900 150`，`preserveAspectRatio="none"`，`width: 100%`；容器圆角 14px + `padding: 14px 16px` + 边 `1px #eceef1` |
| 零线 | `y = 67.5`，`stroke: #eceef1`，`dasharray: 4 4` |
| 网格线 | 两条 `<line class="chart-grid">` 位于 `y=30` 与 `y=105`（**见 §8：这两条实际不显示**） |
| 数值映射 | `x = 40 + i * (820/9)`（≈91.11 间距），`y = 67.5 - v/6*35`（`v ∈ [-6, 6]`，±6 dB 对应 ±35px） |
| 折线 | `stroke-width: 2.5`，`linecap/linejoin: round`，颜色 `#15171a` |
| 面积 | `fill: rgba(21,23,26,.12)` |
| 轴标签 | `+6`（x=6, y=24）/ `0`（y=76）/ `−6`（y=112），10px，`letter-spacing: .6px` |

### 5.8 其它小件

| 组件 | 值 |
|---|---|
| `.badge` | `padding: 3px 8px`，圆角 9999px，10.5px/550，底 `#f2f2f4`，字 `#7b828d`；强调版底 `#15171a` 字 `#fff` |
| `.eq-band` | 96px 宽，`padding: 12px 10px`，圆角 14px，边 `1px #eceef1`，居中；频率标签 10px + `margin-bottom: 10px` |
| `.eq-number input` | 58px 宽，`padding: 4px 6px`，圆角 10px，边 `1px #e4e6ea`，11px 居中 |
| `.form-input` | `padding: 9px 14px`，圆角 9999px，`flex: 1 1 240px`，`min-width: 180px`，13px；focus 时边框变 `#15171a` 且去掉 outline |
| `.vs-select` | `padding: 8px 12px`，圆角 8px，13px |
| `.mod-card` | `padding: 14px 16px`，圆角 14px，`gap: 9px`；`.mod-row` = `grid-template-columns: 1fr 86px`，`gap: 10px` |
| `.mod-input` | 100% 宽，`padding: 5px 8px`，圆角 6px，12px |
| 表格 | `th` `padding: 10px 12px`、10px/600 大写、底 `#fff`、底边 `1px #eceef1`；`td` `padding: 12px`、12px；行 hover `#f7f7f9` |
| `.hub-item` | `padding: 12px 14px`，圆角 12px，底 `#f7f7f9` |
| `.eq-preset-item` | `padding: 10px 12px`，圆角 12px，`gap: 12px`，底 `#f7f7f9`；选中底 `#fff` + `inset 0 0 0 1.5px #15171a` |
| `.led-grid` | `repeat(auto-fill, minmax(44px,1fr))`，`gap: 6px`；色块 `aspect-ratio: 1/1`，圆角 10px，hover `scale(1.28)` + 阴影，`z-index: 2` |
| `.led-mode-chip` | `padding: 4px 11px`，圆角 14px，底 `#f2f2f4`，11px |
| `.toast` | `min-width: 280px; max-width: 360px`，`padding: 14px 16px`，圆角 14px，图标 18px；栈 `right:24px; bottom:24px; gap:10px` |
| `.about-logo` | 52×52，圆角 14px，底 `#f2f2f4`；`.about-hero` `padding: 26px 28px`，`gap: 20px` |
| `.empty-note` / `.eq-preset-empty` | `padding: 26px` / `padding: 18px`，`1px dashed #e4e6ea`，圆角 14px / 12px，12px `--muted`，居中 |

### 5.9 动画 / 过渡（对应 egui 的 `animate_bool` 时长）

| 动作 | 时长 / 曲线 |
|---|---|
| 视图切换 `.view` | `view-in .24s ease`：`opacity .3→1` + `translateY(4px)→0` |
| 导航 hover | `.16s` |
| 开关轨道 | `.2s ease`；把手 `.22s ease` |
| 环形盘进度 | `.4s ease` |
| toast 出现 | `toast-in .2s ease`：`opacity 0→1` + `translateY(8px)→0` |
| toast 消失 | `180ms`：`opacity 0` + `translateY(6px)`，随后 `remove()` |
| 峰值条 | `width .12s linear` |
| LED 色块 hover | `.14s ease` |
| 卡片 hover 阴影 | `.2s ease`（生效层已关闭） |
| 降级 | `@media (prefers-reduced-motion: reduce)` → 全部动画/过渡 `.01ms` |
---

## 6. 交互细节（JS 行为逐条）

> 全站是「本地 HTTP 后端 + 轮询」模型，`fetch` 走页面同源（`127.0.0.1:8737`）。**没有 `localStorage`**：持久化全在后端（`app/data/*.json`、厂商存储）。请求统一 `cache: "no-store"`，15 秒 `AbortController` 超时。

### 6.1 视图切换（tab）

- 触发：点击 `.nav-button`（`data-view`）→ `setView(name)`；或 `hashchange` → `setView(location.hash.slice(1), false)`；初始化读 `location.hash`。
- 行为：把所有 `[data-view-panel]` 的 `hidden` 设为 `panel.dataset.viewPanel !== view`（只显示一个）；命中项加 `aria-current="page"`，其余移除；`history.replaceState` 写 `#view`；`window.scrollTo({top:0, behavior:"smooth"})`。
- 视觉反馈：`.view` 播 `view-in` 动画；导航项换 `#f2f2f4` 底 + 600 字重 + 右侧小圆点。
- 切到均衡器时额外 `requestAnimationFrame(updateEqCurve)` 重绘曲线（隐藏时布局尺寸为 0）。

### 6.2 增益滑块（拖动实时、松手提交）

- `pointerdown` → `state.gainDragging = true`。
- `input` → `paintGain(value)`：**界面立即**更新大数字、`×value/100` 倍率、环形盘 `dashoffset`、状态文案（原始/轻度/标准/强/极限）、概览页 `增强中` 徽标；**不发请求**。
- `change`（松手）→ `POST /api/gain {percent}`，成功后 `loadStatus({quiet:true})` 回读；失败发一条 error toast。
- `pointercancel` / `blur` → `gainDragging = false`。

### 6.3 DRC 开关 + 四段模式

- 开关 `change` → 先 `disabled` 防连点 → `POST /api/drc {enabled, mode}` → 成功回读状态，**失败把 checkbox 回滚成原值**。
- 点某个 `.segment` → `state.drcMode` 立即切换（`.active` + `aria-checked`）→ POST；失败回滚到上一个模式。
- 切换模式会同时改写 `#drcModeHint` 与 `#drcModeDesc` 两行说明。报文里的 `mode = UI 模式 + 1`（UI 1..4 ↔ settings 位域 2..5）。

### 6.4 旁路开关

- `change` → 禁用开关 → `POST /api/bypass` → 成功时**就地**改三处：`当前：…` 文本、徽标文字（`未启用` ↔ `原音`）、徽标 class（加/去 `badge-accent`）；失败回滚 checkbox。

### 6.5 EQ（10 段）

- 拖动滑块 `input` → `syncEqBand(i, v, "slider")`：同步数字框（`toFixed(1)`）、置 `eqDirty`、实时重画折线与面积。
- 直接改数字框 `input` → 同步滑块（不覆盖数字框本身，允许中间态）；`change` 时 `clamp(-6,6)` 再 `toFixed(1)`。
- `change`（松手/失焦）→ `commitEq()` → `POST /api/eq {enabled, bands}`；若上次请求未回，置 `eqQueued`，回包后再补发（**合并连击**）。
- `全部归零` → 10 段全置 0 并立刻 `commitEq()`。
- 应用预设：`POST /api/eqpreset/apply {name}` → 回包的 `bands`/`enabled` 直接灌回界面，**不触发二次提交**。
- EQ 开关 `change` → `POST /api/eq`，失败回滚。

### 6.6 toast（只有错误 toast）

- 唯一入口 `notifyError(title, message)`；**没有成功 toast**（成功只靠数字 / 徽标 / 脚注变化）。
- DOM：`div.toast[role=alert]` = 18px `i-alert` 图标 + `strong`（标题）+ `span`（正文）+ `button.toast-close`（`×`）。
- 行为：append 到 `#toastStack`（`aria-live="polite"`），`setTimeout(close, 5200)`；点 `×` 或超时 → 加 `.hide` → 180ms 后 `remove()`。
- 文案：`失败 <动作名>` + 错误详情（`HTTP 500 · …` 截断 100 字符）。

### 6.7 语言切换

- `#langSelect` 的 `change` → `POST /api/i18n/set {lang}` → 重新 `GET /api/i18n` 取 `strings` 字典 → 遍历所有 `[data-i18n]` / `[data-i18n-aria]` / `[data-i18n-title]` / `[data-i18n-placeholder]` 回填 → `dispatchEvent("i18n:change")`。
- 各脚本监听 `i18n:change` 后重渲染动态列表（预设、设备行、曲线、脚注）。
- 字典缺的 key 会**原样显示 key**（截图侧栏出现 `ui.nav.hubnew` 就是这个原因）。

### 6.8 轮询与可见性

| 定时器 | 周期 | 条件 |
|---|---|---|
| `loadStatus({quiet:true})` | `2000ms` | `!document.hidden` |
| `pollMeter`（实时峰值） | `1500ms` | 设备页可见时 |
| 端点列表刷新 | 定时触发 | 仅当 `#view-devices` 未隐藏 |
| 自动切换前台进程 | 定时触发 | 仅当 `#view-profiles` 未隐藏 |
| 参数库 / 厂商存储 | 定时触发 | `document.hidden` 或 `#view-catalog` 隐藏时跳过 |

另有 `document.addEventListener("visibilitychange")`：页面重新可见时立刻 `loadStatus({quiet:true})` 补齐状态。

### 6.9 其它就地反馈

- `#vsProfile` / `#vpProfile` 变更 → `renderVendorProps` 重渲染值表。
- 效果模块卡：卡内 checkbox `change` → 该卡加/去 `.is-on`（`#fff` 底 + `inset 0 0 0 1.5px #15171a`）。
- 写模块：`写入` 点击 → 按钮 `disabled` → 收集 `[data-k]`（checkbox 取 `1/0`，其余取 `value`）→ `POST /api/module {id, values, live_only:true, profile}` → 脚注显示 `已写入 k=v, ...`。
- 预设卡 `.preset-card`：点击 → 全部卡 `aria-pressed="false"` → 当前卡 `"true"` → `POST /api/preset`。
- 表格行按钮（默认/静音/启用/禁用）：操作后 `queueEndpointRefresh()` 合并刷新，避免 6 个端点各发一次请求。
---

## 7. 用 egui 实现时的落地建议

### 7.1 总体骨架

```
egui::TopBottomPanel::top("topbar").exact_height(56.0)   // 图标块 34 + 两行文字 + 胶囊 + 右对齐语言下拉
egui::SidePanel::left("nav").exact_width(248.0)          // 8 个自绘 nav item + 底部状态块（add_space 撑到底）
egui::CentralPanel::default()                            // ScrollArea::vertical() 包一层
    └ ui.allocate_ui_with_layout(vec2(1280.0, ..), Layout::top_down(Align::Min), ...)   // 居中 1280
```

- 内容区留白：左右 `32`、上 `30`、下 `64`，用 `ui.add_space` 或 `Frame::inner_margin`。
- 卡片统一：`Frame::none().fill(Color32::WHITE).rounding(Rounding::same(20.0)).inner_margin(Margin::symmetric(22, 20))`，**不加 stroke / shadow**（生效层已关闭）。
- 页面切换不要用 `ui.selectable_value` 藏 panel，直接 `match current_page { … }`，再给切换加 `ctx.animate_bool_with_time(id, true, 0.24)` 做 `opacity .3→1` + `4px` 位移（`Painter::translate` + `multiply_opacity`）。

### 7.2 必须自绘的组件

| 组件 | 原因 | 建议结构 |
|---|---|---|
| **导航胶囊** | `selectable_label` 的选中/hover 底色来自全局 `Visuals`，且不带右侧小圆点 | `let (rect, resp) = ui.allocate_exact_size(vec2(w, 41.7), Sense::click());` → `painter.rect_filled(rect, 12.0, if active {#f2f2f4} else if resp.hovered() {#f7f7f9} else {TRANSPARENT})` → 画 17px 图标 + 14px 文字（active 用粗体）→ active 时 `painter.circle_filled(pos2(rect.right()-15.0, rect.center().y), 2.5, TEXT)` |
| **开关** | egui 无原生开关 | `fn toggle(ui,&mut bool)->Response`：`allocate_exact_size(vec2(46.0,26.0), Sense::click())`；轨道 `rect_filled(rect, 13.0, if on {#15171a} else {#e9ebef})`；`let t = ctx.animate_bool_with_time(id, on, 0.22)`；`x = lerp(3.0, 23.0, t)`；`circle_filled(pos2(x+10.0, 13.0), 10.0, WHITE)`；阴影叠两层极淡色模拟 |
| **滑块** | `Slider` 把手是细圆点、轨道高度固定，且不支持「拖动实时 / 松手提交」的语义分离 | `allocate_exact_size(vec2(w,20.0), Sense::click_and_drag())`；轨道 `rect_filled(band, 3.0, #e9ebef)`；已填充段 `#15171a`；把手 20px 白圆 + `Stroke::new(1.0,#e4e6ea)`；`if resp.dragged() { *v = 反算(pos) }`；提交判定 `resp.drag_stopped()` |
| **分段胶囊（DRC 模式）** | 同上 | 外层 `Frame::none().fill(#f7f7f9).rounding(999.0).inner_margin(3.0)` + `ui.horizontal(2.0)`；每段 `allocate_exact_size(size, Sense::click())`，选中画白底胶囊 + 文字 `#000`，未选中文字 `#7b828d` |
| **环形增益盘** | egui 无弧线描边 | `Shape::line` 沿弧采样 64 段：`PathStroke::new(16.0, color)`；圆头端点补两个 `circle_filled`；中心三个不同字号 `painter.text` |
| **EQ 折线 + 面积** | 需要半透明填充与 2.5px 圆头折线 | `Shape::convex_polygon(points+baseline, rgba(21,23,26,.12), Stroke::NONE)` + `Shape::line(points, Stroke::new(2.5, TEXT))`；`painter.translate` 到图表 rect 左上，再按 `rect.width()/900.0` 缩放 |
| **表格** | 表头 10px 大写 + `td` 12px + 整行 hover 染色 | `egui_extras::TableBuilder`（推荐）或 `Grid` + 自绘表头背景；行 hover 用 `resp.hovered()` 后 `painter.rect_filled(row_rect, 0.0, #f7f7f9)` 铺在内容下层 |
| **徽标 badge** | egui 无 | `Frame::none().fill(bg).rounding(999.0).inner_margin(Margin::symmetric(8,3))` + `Label::new(RichText::new(t).size(10.5))` |
| **toast** | 无 | `egui::Area::new(id).anchor(Align2::RIGHT_BOTTOM, vec2(-24.0,-24.0)).order(Order::Foreground)` + 圆角 14 的 `Frame` + `Shadow { offset: vec2(0.0,12.0), blur: 32.0, spread: -14.0, color: rgba(20,24,32,.28) }`；`ctx.request_repaint_after(Duration::from_millis(5200))` 到期移除 |
| **LED 色块网格** | 需要正方形格子 + hover 放大 | `Grid` + 每格 `allocate_exact_size(vec2(s,s), Sense::hover())`；`rect_filled(rect, 10.0, color)`；hover 时以 `rect.center()` 为锚放大 1.28 倍并提到上层 |

### 7.3 可直接用 egui 原生的部分

| 需求 | 用法 |
|---|---|
| 滚动 | `ScrollArea::vertical().auto_shrink([false,false])` |
| 单行文本输入（`.form-input`） | `Frame::none().fill(WHITE).rounding(999.0).stroke(Stroke::new(1.0, #e4e6ea))` 包 `TextEdit::singleline().frame(false)`；获得焦点时把 stroke 换成 `#15171a` |
| 数字输入（`.mod-input` / `vpVal`） | `egui::DragValue::new(&mut v).range(min..=max)`，或 `TextEdit` + `clamp`；表格内固定宽用 `ui.add_sized([86.0, 24.0], …)` |
| 下拉（`vs-select` / `langSelect`） | `egui::ComboBox::from_id_salt(...).selected_text(...)`，`ui.style_mut().visuals.widgets` 调成 8px 圆角、`#e4e6ea` 边 |
| 普通 / 幽灵按钮 | `.btn` → `Button::new(t).fill(#15171a)`；`.button` → `Button::new(t).fill(WHITE)` + `visuals.widgets.inactive.bg_stroke = #eceef1`；胶囊圆角用 `Rounding::same(999.0)` |
| 卡头 + 分隔线 | `ui.horizontal(...)` + `ui.separator()`（把 `visuals.widgets.noninteractive.bg_stroke` 设为 `#eceef1`） |
| 详情键值行 | `Grid::new(id).num_columns(2)` + 底边用 `ui.painter().hline(...)` 画 1px |

### 7.4 字体与 DPI

- `1 CSS px = 1 egui point`；`ctx.set_pixels_per_point(dpi/96)`，避免 156px 环形盘在 150% 缩放下被二次采样。
- `FontDefinitions::default()` 里把 `FontFamily::Proportional` 前置为 `["msyh", "segoeui"]`，`FontFamily::Monospace` 前置为 `["cascadiamono", "consola"]`；`FontData` 用 `from_owned(include_bytes!(r"…\msyh.ttc"))` 时注意 TTC 需要 `index = 0`，若当前 egui 版本不支持 TTC 索引就直接用 `Deng.ttf`。
- 中文 14pt 在 egui 里比浏览器略「瘦」，给 `Style::text_styles` 显式表（Body 14 / Button 12 / Small 11 / Heading 15 / Monospace 13），避免默认档跳变。

### 7.5 状态机建议

- `AppState { page: Page, status: Status, gain: f32, drc: {enabled, mode}, bypass: bool, eq: {enabled, bands: [f32;10]}, … }`。
- 「拖动中」与「已提交」分离：`gain_drag: bool`、`gain_dirty: bool`；`drag_stopped()` 时才 `pending.push(Cmd::SetGain)`。
- 后端调用放独立线程 + `crossbeam` channel，UI 只读快照（对应参考站的 `state.status`）；轮询用 `ctx.request_repaint_after(Duration::from_secs(2))`，用 `ctx.input(|i| i.focused)` 代替 `document.hidden` 做节流。
- 错误通路统一走 `toast_queue: VecDeque<Toast>`，5200ms 弹出，对应 `notifyError`。

### 7.6 组件复用表（把 8 个页面压到 12 个 widget）

| widget | 复用页面 |
|---|---|
| `panel(title, desc, badge, body)` | 全站 20+ 张卡 |
| `spec_grid(&[(label, value)])` | 概览设备卡、驱动、固件、装置信息、厂商存储 |
| `switch_row(title, sub, &mut bool)` | 增强 ×2、均衡器、配置档 |
| `slider_row(label, min, max, step, &mut f32)` | 增益、左右平衡 |
| `segmented(&mut usize, &[&str])` | DRC 模式（可复用于自有页） |
| `data_table(cols, rows)` | 6 张表 |
| `badge(text, kind)` | 全站 |
| `dial(value, max)` | 概览 |
| `eq_curve(&[f32;10])` | 均衡器 |
| `toggle(&mut bool)` | 全站 5 处 + 19 个模块 |
| `toast_stack()` | 全站 |
| `hero(heading, sub, actions)` | 8 个页头 |
---

## 8. 参考站自身缺陷（复刻时顺手修掉，别照抄）

1. **`hubnew` 页永远打不开**：`setView()` 的白名单是 `["overview","enhance","equalizer","devices","profiles","catalog","about"]`，**漏了 `hubnew`**，点「HUB 新能力」会回落到概览。
2. **EQ 图的两条水平网格线不显示**：`.chart-grid` 在 CSS 里是布局用的 `display:grid`（给容器），SVG 里却把同一个类名用在 `<line>` 上且未定义 `stroke` → 两条线不可见。新实现应显式给 `y=30 / y=105` 上 `#eceef1` 描边。
3. **`ui.nav.hubnew` 缺 i18n 词条**：截图侧栏直接渲染出 `ui.nav.hubnew` 原文。
4. **`--fill` 变量只写不读**：`paintGain()` 里 `style.setProperty("--fill", …)`，但没有任何 CSS 规则消费它，滑块「已填充段」实际不存在。
5. **均衡器工具栏 HTML 破损**：`<svg class="icon"><svg class="icon"><use href="#i-refresh">…` 出现嵌套 `<svg>` 且缺闭合，`全部归零` 按钮内还多一个 `</button>`。
6. **驱动子面板位置错乱**：`#driverPanel` 是 `view-devices` 的第一个子节点，排在 `.page-heading` **之前**，视觉上像一块无标题卡压在页头上方。新实现应放到页头之后、设备表格之前。

---

## 9. 自有页的插入位（本项目要在官方页之外加的两页）

参考站是纯音频控制台，本项目还要挂「传感器虚拟偏移」「按键扫描率」。按 3.2 的骨架，**新页只能追加在 `#view-about` 之前**，导航顺序变成：

`概览 / 增强 / 均衡器 / 设备 / 配置档 / 参数库 / 虚拟偏移 / 按键扫描率 / HUB 新能力 / 关于`

新页不要新造视觉，全部复用既有组件：

- 页头：`.page-heading`（眉标 10px 大写 + `h1 25px/600` + 副标 12px + 右侧 `.badge`）。
- 主体：两列 `panel` 栅格（`repeat(auto-fit, minmax(280px,1fr)); gap: 20px`），与「增强」页同构。
- 曲线 / 示意：复用 5.7 的 `viewBox 0 0 900 150` 画法（`stroke-width 2.5` 折线 + `rgba(21,23,26,.12)` 面积 + `#eceef1` 零线 4-4 虚线）。
- 数值：一律 `Cascadia Mono` + 一位小数；标签 10px 大写 `#a3a8b2`，值 15px/600（对齐 `.vs-value`）。
- 危险操作：用 `.badge-danger`（`#c0392b`）标识，实心按钮仍是 `#15171a`，**不引入新色相**——整站只有一个强调色（黑）。---

## 10. 附：实测校验（同目录 `layout_map.json`，headless Chrome 1600×1000、DPR 1）

为验证上文的 CSS 推算值与真实布局一致，另有一份同页实测数据（`layout_map.json`，`method` 为逐元素 `getBoundingClientRect`）。抽查结果如下，**与 CSS 推算完全吻合**：

| 元素 | 实测值 (x, y, w, h) | 与 CSS 推算的对应关系 |
|---|---|---|
| 导航项 `.nav-button`（概览） | `18, 120.2, 211, 41.7` | 侧栏 248 − 18×2 − 1px 边框 = 211；高 41.7 |
| 导航项间距 | `165.9 − 120.2 = 45.7` | 41.7 + `gap: 4px` |
| 内容区左边界 | `x = 316` | 248 + 居中留白 36（(1352−1280)/2）+ `padding: 32` |
| `#gainRange` 滑块 | `340, 1135.2, 348, 16` | 原生 range 高度 16px（印证 5.4「无自定义轨道高度」） |
| `#diBalance` 滑块 | `394.4, 5344.7, 160, 16` | `.di-meter-row` 里 `width: 160px` |
| `.form-input`（`#eqPresetName`） | `338, 2152.2, 1008, 40.1` | 9+9 内边距 + 13px×1.55 行高 20.15 + 2px 边 = 40.15 |
| `.vs-select`（`#vsProfile` / `#langSelect`） | 高 `37` | 8+8 内边距 + 13px×1.55 = 36.15 + 2 边框 ≈ 37 |
| 卡片内左内边距 | 控件 `x = 338`，卡片 `x = 316` | 316 + 22 = 338（`padding: 20px 22px`） |

> 实测数据只用于交叉校验，**规范正文的取值仍以 HTML/CSS 原文为准**；两者出现分歧时以原文为准并记录差异。