//! Windows 실행 파일에 아이콘과 이름을 넣는다.
use std::{env, path::Path, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=win");
    println!("cargo::rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return;
    }
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("seoul.res.o");
    let tool = if cfg!(windows) { "windres" } else { "x86_64-w64-mingw32-windres" };
    match Command::new(tool).current_dir("win").args(["-c", "65001", "-O", "coff", "seoul.rc", "-o"]).arg(&out).status() {
        Ok(s) if s.success() => println!("cargo::rustc-link-arg-bins={}", out.display()),
        _ => println!("cargo::warning=아이콘을 넣지 못했습니다 ({tool} 없음)"),
    }
}
