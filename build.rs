//! 跨平台构建脚本：
//! 当目标平台为 Windows（无论是 Windows 本机编译，还是在 macOS/Linux 上通过 `cargo-xwin` / `mingw` 交叉编译）时，
//! 自动将 `assets/icon.ico` 编译为 `.res` 资源并链接进 `wordbank.exe`，零外部构建依赖。

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_icon();
    }
}

fn embed_windows_icon() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico_path = manifest_dir.join("assets").join("icon.ico");
    if !ico_path.is_file() {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_file = out_dir.join("wordbank_icon.rc");
    let res_file = out_dir.join("wordbank_icon.res");

    let ico_escaped = ico_path.to_string_lossy().replace('\\', "\\\\");
    let rc_content = format!("1 ICON \"{ico_escaped}\"\n");
    if fs::write(&rc_file, rc_content).is_err() {
        return;
    }

    // 1. 优先尝试 Windows SDK rc.exe（Windows 本机）或 llvm-rc（macOS/Linux + cargo-xwin）
    if let Some((rc_bin, is_llvm)) = find_rc_tool() {
        let mut cmd = Command::new(&rc_bin);
        if !is_llvm {
            cmd.arg("/nologo");
        }
        let status = cmd.arg("/fo").arg(&res_file).arg(&rc_file).status();
        if let Ok(st) = status
            && st.success()
            && Path::new(&res_file).is_file()
        {
            println!("cargo:rustc-link-arg={}", res_file.display());
            return;
        }
    }

    // 2. 兜底尝试 GNU windres（mingw 交叉编译）
    for windres in ["x86_64-w64-mingw32-windres", "windres"] {
        let status = Command::new(windres)
            .args([
                "-O",
                "coff",
                &rc_file.to_string_lossy(),
                &res_file.to_string_lossy(),
            ])
            .status();
        if let Ok(st) = status
            && st.success()
            && Path::new(&res_file).is_file()
        {
            println!("cargo:rustc-link-arg={}", res_file.display());
            return;
        }
    }

    println!("cargo:warning=未找到 rc.exe / llvm-rc / windres，跳过 exe 内嵌图标资源");
}

fn find_rc_tool() -> Option<(PathBuf, bool)> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some((PathBuf::from("rc.exe"), false));
    }
    if Command::new("llvm-rc").arg("/?").output().is_ok() {
        return Some((PathBuf::from("llvm-rc"), true));
    }

    #[cfg(target_os = "windows")]
    {
        let kits_bin = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut candidates: Vec<PathBuf> = fs::read_dir(kits_bin)
            .ok()?
            .flatten()
            .map(|e| e.path().join("x64").join("rc.exe"))
            .filter(|p| p.is_file())
            .collect();
        candidates.sort();
        if let Some(p) = candidates.pop() {
            return Some((p, false));
        }
    }

    None
}
