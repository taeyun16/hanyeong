//! AppKit 편집기를 Rust 실행 파일에 정적으로 포함한다. 릴리스의 두 타깃을 각각 빌드한다.
use std::{env, io, path::PathBuf, process::Command};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=src/Settings.m");
    println!("cargo:rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return Ok(());
    }
    let (arch, min) = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => ("arm64", "11.0"),
        Ok("x86_64") => ("x86_64", "10.12"),
        _ => return Err(io::Error::other("지원하지 않는 macOS 아키텍처")),
    };
    let min = env::var("MACOSX_DEPLOYMENT_TARGET").unwrap_or_else(|_| String::from(min));
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("OUT_DIR"))?);
    let object = out.join("Settings.o");
    if !Command::new("xcrun")
        .args([
            "clang",
            "-arch",
            arch,
            &format!("-mmacosx-version-min={min}"),
            "-fobjc-arc",
            "-Os",
            "-Wall",
            "-Wextra",
            "-c",
            "src/Settings.m",
            "-o",
        ])
        .arg(&object)
        .status()?
        .success()
    {
        return Err(io::Error::other("AppKit 설정 창 컴파일 실패"));
    }
    if !Command::new("xcrun")
        .args(["libtool", "-static", "-o"])
        .arg(out.join("libhysettings.a"))
        .arg(object)
        .status()?
        .success()
    {
        return Err(io::Error::other("AppKit 설정 창 아카이브 생성 실패"));
    }
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=hysettings");
    println!("cargo:rustc-link-lib=framework=Foundation");
    Ok(())
}
