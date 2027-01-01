//! 把 assets/app.rc（图标 + 版本信息）编成 COFF 目标文件并链进 exe。
//!
//! MSVC 的 link.exe 能直接吃 windres 产出的 COFF，所以没有 rc.exe 的机器也能带上资源；
//! 之前直接链 .res 会被静默忽略，exe 因此既没有图标也没有版本信息。

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let assets = manifest.join("assets");
    let rc = assets.join("app.rc");
    let obj = assets.join("icon_res.o");

    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/icon_res.o");

    if rc.exists() {
        build_object(&assets, &obj);
    }

    if obj.exists() {
        println!("cargo:rustc-link-arg-bins={}", obj.display());
    }
}

/// 找得到 windres 就重新编译一次；找不到就沿用已生成的目标文件
fn build_object(assets: &Path, obj: &PathBuf) {
    const CANDIDATES: [&str; 4] = [
        r"C:\vt3s\mingw64\bin\windres.exe",
        r"D:\agent\DSH NEXT\Harness\workspace\default-workspace\vt3s-tuner\toolchain\mingw64\bin\windres.exe",
        "windres.exe",
        "x86_64-w64-mingw32-windres.exe",
    ];
    for exe in CANDIDATES {
        let status = Command::new(exe)
            .current_dir(assets)
            .args(["-i", "app.rc", "-o", "icon_res.o", "-O", "coff"])
            .status();
        if matches!(status, Ok(s) if s.success()) {
            return;
        }
    }
    if !obj.exists() {
        println!("cargo:warning=windres 不可用且 assets/icon_res.o 缺失，exe 将没有图标资源");
    }
}
