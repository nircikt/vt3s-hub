# VT3S HUB v1.0.30 发布说明

修复侧栏导航阴影错位、安装器 740 提权弹窗，删除固件页两个官方外链按钮，并解析出接收器固件版本。

## 修复与改进

1. **侧栏导航胶囊错位**
   - 根因：旧代码用 `idx * 42` 预估胶囊纵坐标，并让透明度动画跟随 `stable_dt`；egui 静止后停止重绘，动画会停在两行之间。
   - 修复：`src/widgets.rs` 新增 `nav_item_with_pill()`，胶囊、图标与文字共用同一次 `allocate_exact_size` 的 `rect`；激活胶囊二值绘制，hover 仅在非激活行绘制；`src/anim.rs` 新增基于真实墙钟时间的 `ease_wall()` / `press_scale_wall()`。
2. **安装器 740「请求的操作需要提升」**
   - 根因：HKCU `AppCompatFlags\Layers` 中残留 `D:\VT3S HUB\vt3s-hub.exe` 的 `RUNASADMIN` 兼容项，而程序自身清单声明 `asInvoker`；静默安装器还会在安装结束自动拉起 exe。
   - 修复：`installer/vt3s-hub.iss` 删除静默 `runhidden` 启动行，安装后自动清理该 `RUNASADMIN` 兼容项；本机已清理，静默安装退出码 0，安装后 `--selftest` 正常。
3. **固件页精简**
   - 删除鼠标固件卡片中的「下载官方驱动」和「官方下载页」两个按钮，保留官方最新驱动信息文字与「检查官方固件更新」「查看更新」「重新读取」。
4. **接收器固件分析并读出**
   - 官方 A HUB 的接收器/鼠标固件版本走 `06 B0 00/01` 只读命令，在 33 字节 Feature 0x08 通道返回 ACK + 4 字节小端版本，而非此前假设的 65 字节消息族。
   - `src/hid.rs` 新增 `read_fw_version()`，在快照中只读采集接收器 USB 与透传/主控版本；`src/model.rs` 增加 `receiver_usb_version` / `receiver_fw_version`；`src/pages/firmware.rs` 显示实测结果（本机：`接收器 USB V0.41 · 透传/主控 V2.06`），读不到时仍显示 `—`，不猜数字。
   - `src/selftest.rs` 新增 `receiver_firmware_channel` 检查项。
5. **二进制版本资源**
   - `assets/app.rc` 的 `FILEVERSION/PRODUCTVERSION` 更新为 `1,0,30,0`，资源管理器显示 `1.0.30`。

## 验证

| 项目 | 结果 |
|---|---|
| `cargo test --release --offline` | 27 passed, 0 failed |
| `D:\VT3S HUB\vt3s-hub.exe --selftest` | `RESULT=ALL_PASS`（9 项） |
| `ISCC.exe installer\vt3s-hub.iss` | Successful compile |
| 静默安装 `/VERYSILENT /SUPPRESSMSGBOXES` | 退出码 0，无 740 弹窗 |
| `--shot --page 6` 固件页截图 | 两个按钮已删除；接收器固件显示 `V2.06` / `V0.41`；导航灰块与「固件」对齐 |
| `--shot --page 7` 关于页截图 | 「关于」灰块与文字对齐 |

## 文件校验（SHA256）

- `VT3S-HUB-1.0.30-Setup.exe`：`ca61b7f34a7d9fc66148128b2246172ff19a5c24b731a0e6a1529969d29338c0`
- `vt3s-hub.exe`：`9af99f12dde2447966d96563b1c12fcaf6bb77ecc79b53cd5719649962fcb7c4`
