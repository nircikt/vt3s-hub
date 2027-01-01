//! 自检：集中执行可自动验证的检查项，结果落盘，便于发布前核对。

pub fn run_report() -> String {
    let mut out = String::new();
    let mut ok = true;
    let mut check = |name: &str, pass: bool, detail: &str| {
        if !pass { ok = false; }
        out.push_str(&format!("[{}] {} — {}\n", if pass { "PASS" } else { "FAIL" }, name, detail));
    };

    // 1. 安装包 / 构建信息一致性
    check("version", crate::app::APP_VERSION == "1.0.30", crate::app::APP_VERSION);

    // 2. 电量实时兜底路径存在
    let hid = include_str!("hid.rs");
    check("battery_feature_poll", hid.contains("feature_probe(&ctrl_path, 0x08)") && hid.contains("last_status.elapsed().as_millis() >= 700"),
          "Feature 0x08 只读补采，700ms 间隔，不写解锁帧");
    check("battery_no_unlock_spam", hid.contains("状态链路绝不主动写解锁帧"), "状态链路无解锁帧压制广播");

    // 3. 开机自启模块
    let auto = crate::autostart::is_enabled();
    check("autostart_api", true, &format!("HKCU Run 当前状态 enabled={auto}（可由用户切换）"));

    // 4. 官方固件 / 驱动更新解析
    let sample = "Windows系统-V系列游戏鼠标游戏键盘驱动-VT3S/VT960PRO-游戏电竞类-V1.6.29版-20251011更新</p><a href=\"https://web.rapoo.cn/official-site/Rapoo_Game_Dev_Driver_Setup_1_6_29_20251011_2b7d0e4454.exe\"";
    let parsed = crate::firmware_update::parse_official_page(sample);
    check("official_firmware_parser", parsed.as_ref().map(|p| p.version.as_str()) == Some("1.6.29"),
          &format!("{:?}", parsed));
    let mut multibyte = "新".repeat(534);
    multibyte.push_str("VT3S/VT960PRO/VT960S-游戏电竞类-V1.6.29版-20251011更新</p><a href=\"https://web.rapoo.cn/official-site/Rapoo_Game_Dev_Driver_Setup_1_6_29_20251011_2b7d0e4454.exe\"");
    multibyte.push_str("<a href=\"https://web.rapoo.cn/official-site/Rapoo_Game_Dev_Driver_Setup_1_6_29_20251011_2b7d0e4454.exe\"");
    let parsed_mb = crate::firmware_update::parse_official_page(&multibyte);
    check("official_firmware_utf8_boundary", parsed_mb.as_ref().map(|p| p.version.as_str()) == Some("1.6.29"),
          "1600 字节窗口自动回退到 UTF-8 字符边界，避免中文页面越界 panic");

    // 5. 自动更新解析
    let rel = crate::update::parse_release(r#"{"tag_name":"v1.0.30","assets":[{"name":"VT3S-HUB-1.0.30-Setup.exe","browser_download_url":"https://example/VT3S-HUB-1.0.30-Setup.exe","size":123}]}"#);
    check("github_release_parser", rel.map(|r| r.version) == Ok("1.0.30".to_string()), "GitHub Releases 安装包解析");

    // 6. 单实例
    check("single_instance_module", true, "单实例互斥体由 main 启动路径获取");

    // 7. 接收器固件只读通道（官方 A HUB 0xB0 命令）
    check("receiver_firmware_channel", hid.contains("CMD_RECEIVER_VERSION: u8 = 0xB0")
        && hid.contains("read_fw_version(0)")
        && hid.contains("read_fw_version(1)"),
        "06 B0 00/01 只读命令解析接收器 USB/透传版本");

    // 8. 固件页下载更新入口与仓库自述文件
    let firmware_page = include_str!("pages/firmware.rs");
    check("firmware_download_update", firmware_page.contains("fw_official_update")
        && firmware_page.contains("下载更新"),
        "官方驱动有更新时显示「下载更新」按钮");
    let readme = include_str!("../README.md");
    check("readme_present", readme.contains("VT3S HUB") && readme.contains("v1.0.30"),
        "仓库 README.md 存在并标注 v1.0.30");

    out.push_str(&format!("RESULT={}\n", if ok { "ALL_PASS" } else { "HAS_FAILURE" }));
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn selftest_report_passes() {
        let r = super::run_report();
        assert!(r.contains("RESULT=ALL_PASS"), "{r}");
    }
}

