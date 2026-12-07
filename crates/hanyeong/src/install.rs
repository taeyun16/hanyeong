//! `install` 과 `uninstall`: `/Applications/hanyeong.app`(쓸 수 없으면 `~/Applications`)을 만들고
//! 로그인할 때 뜨게 한다.
//!
//! brew·curl·cargo 어느 쪽으로 받았든 실행 파일 하나만 있으면 된다. 지금 도는 실행 파일을 번들 안에
//! 복사하므로, 새 버전을 받으면 `install` 을 다시 돌린다. 무엇을 어디에 쓸지는 `hanyeong_core::install`
//! 이 정하고, 여기서는 둘러보고 파일을 쓰고 `codesign`·`launchctl` 을 부르기만 한다.

use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::process::{Command, Stdio};

use hanyeong_core::args::Keys;
use hanyeong_core::install::{self, Found, LABEL, Paths, Spot};

/// 번들 아이콘의 원본(256×256). 설치할 때 `sips` 로 icns 로 바꾼다. icns 를 그대로 넣으면 실행 파일이
/// 두 배 가까이 커진다.
const ICON_PNG: &[u8] = include_bytes!("../../../assets/icon.png");

fn quiet(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

pub(crate) fn home() -> Option<String> {
    std::env::var("HOME")
        .ok()
        .filter(|home| home.starts_with('/'))
}

/// `launchctl` 의 사용자 도메인(`gui/<uid>`).
pub(crate) fn domain() -> Option<String> {
    let output = Command::new("id").arg("-u").output().ok()?;
    let uid = String::from_utf8(output.stdout).ok()?;
    let uid = uid.trim();
    (!uid.is_empty() && uid.bytes().all(|byte| byte.is_ascii_digit())).then(|| format!("gui/{uid}"))
}

/// 돌고 있으면 멈춘다. 멈출 때 `run` 이 매핑과 단축키를 스스로 되돌린다.
fn stop(domain: &str) {
    quiet("launchctl", &["bootout", &format!("{domain}/{LABEL}")]);
    // 권한 안내를 새로 하도록 지난 표시를 지운다.
    quiet("defaults", &["delete", LABEL, "trust.prompted"]);
}

fn remove_dir(path: &str) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn remove_file(path: &str) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// 지금 사용자의 번호. 홈 폴더의 주인으로 본다.
fn me(home: &str) -> Option<u32> {
    fs::metadata(home).ok().map(|meta| meta.uid())
}

/// 앱 자리에 무엇이 있는지 본다. 링크는 따라가지 않는다. 알 수 없으면 남의 것으로 친다.
fn found(paths: &Paths, me: u32) -> Found {
    let meta = match fs::symlink_metadata(&paths.app) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Found::Nothing,
        Err(_) => return Found::Other,
    };
    if !meta.is_dir() {
        return Found::Other;
    }
    match fs::read_to_string(&paths.info_plist) {
        Ok(text) if install::is_ours(&text) => Found::Ours {
            mine: meta.uid() == me,
        },
        _ => Found::Other,
    }
}

/// 남의 자리라 건드리지 않을 때 남길 말.
fn passing(paths: &Paths, found: Found) {
    match found {
        Found::Ours { mine: false } => out!(
            "{} 은 이 Mac 의 다른 사용자가 설치한 것이라 건드리지 않습니다.",
            paths.app
        ),
        Found::Other => out!(
            "{} 에 hanyeong 이 아닌 것이 있어 건드리지 않습니다.",
            paths.app
        ),
        Found::Nothing | Found::Ours { mine: true } => {}
    }
}

/// 앞의 자리부터 번들을 써 본다. 쓴 자리를 돌려준다.
fn place(home: &str, me: u32, exe: &[u8]) -> Option<Paths> {
    for paths in install::candidates(home) {
        let found = found(&paths, me);
        if install::spot(found) == Spot::Pass {
            passing(&paths, found);
            continue;
        }
        match write_bundle(&paths, exe) {
            Ok(()) => return Some(paths),
            Err(error) if install::try_next(error.kind()) => {
                out!("{} 에 쓸 수 없어({error}) 다음 자리에 둡니다.", paths.app);
                // 비었거나 내 것이던 자리라, 쓰다 만 것은 지운다.
                let _ = remove_dir(&paths.app);
            }
            Err(error) => {
                err!("hanyeong: 설치하지 못했습니다: {}: {error}", paths.app);
                return None;
            }
        }
    }
    err!("hanyeong: 앱을 둘 자리가 없습니다");
    None
}

/// 설치한 자리가 아닌 곳에 남은 내 번들을 지운다. 0.1.3 까지는 `~/Applications` 에 두었다.
fn clear_others(home: &str, me: u32, installed: &Paths) {
    for paths in install::candidates(home) {
        if paths.app == installed.app || !install::removable(found(&paths, me)) {
            continue;
        }
        match remove_dir(&paths.app) {
            Ok(()) => out!("예전 자리의 앱을 지웠습니다: {}", paths.app),
            Err(error) => err!(
                "hanyeong: 예전 자리의 앱을 지우지 못했습니다: {}: {error}",
                paths.app
            ),
        }
    }
}

fn write_bundle(paths: &Paths, exe: &[u8]) -> io::Result<()> {
    remove_dir(&paths.app)?;
    fs::create_dir_all(&paths.macos)?;
    fs::create_dir_all(&paths.resources)?;
    fs::write(&paths.exe, exe)?;
    fs::set_permissions(&paths.exe, fs::Permissions::from_mode(0o755))?;
    fs::write(
        &paths.info_plist,
        install::info_plist(env!("CARGO_PKG_VERSION")),
    )?;
    let png = format!("{}/icon.png", paths.resources);
    let icns = format!("{}/AppIcon.icns", paths.resources);
    fs::write(&png, ICON_PNG)?;
    if !quiet("sips", &["-s", "format", "icns", &png, "--out", &icns]) {
        err!("hanyeong: 아이콘을 만들지 못했습니다. 아이콘 없이 설치합니다");
    }
    remove_file(&png)
}

fn write_agent(paths: &Paths, keys: Keys) -> io::Result<()> {
    fs::create_dir_all(&paths.agents)?;
    fs::create_dir_all(&paths.logs)?;
    fs::write(&paths.agent, install::launch_agent(paths, keys))
}

/// `tools/setup_signing.sh` 로 만든 인증서의 SHA-1. 신뢰 설정을 바꾸지 않은 인증서라 이름이 아니라
/// 해시로 고른다.
fn local_identity(home: &str) -> Option<String> {
    let keychain = format!("{home}/Library/Keychains/login.keychain-db");
    let output = Command::new("security")
        .args([
            "find-certificate",
            "-c",
            install::SIGNING_CERT,
            "-Z",
            &keychain,
        ])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    install::sha1_of(&text).map(String::from)
}

/// 서명한다. 전용 인증서가 있으면 그것으로, 없으면 임시(ad-hoc) 서명. 고정 서명이면 접근성 권한이
/// "이 인증서로 서명한 dev.hanyeong" 에 묶여 새 버전을 설치해도 남는다.
fn sign(home: &str, paths: &Paths) {
    let identity = local_identity(home);
    let with = identity.as_deref().unwrap_or("-");
    let signed = quiet(
        "codesign",
        &["--force", "--sign", with, "--identifier", LABEL, &paths.app],
    );
    match (signed, identity.is_some()) {
        (false, _) => {
            err!("hanyeong: 서명하지 못했습니다(codesign). 접근성 권한이 붙지 않을 수 있습니다")
        }
        (true, true) => {
            out!("전용 인증서로 서명했습니다. 새 버전을 설치해도 접근성 권한이 남습니다.")
        }
        (true, false) => out!(
            "임시 서명입니다. 새 버전을 설치하면 접근성 권한을 다시 줘야 할 수 있습니다(README 의 \"권한 유지하기\")."
        ),
    }
}

pub fn install(keys: Keys) -> bool {
    let (Some(home), Some(domain)) = (home(), domain()) else {
        err!("hanyeong: 홈 폴더나 사용자 번호를 알 수 없습니다");
        return false;
    };
    let Some(me) = me(&home) else {
        err!("hanyeong: 홈 폴더의 주인을 알 수 없습니다: {home}");
        return false;
    };
    // 번들 안의 실행 파일로 다시 설치할 수도 있으므로, 번들을 지우기 전에 읽어 둔다.
    let exe = match std::env::current_exe().and_then(fs::read) {
        Ok(exe) => exe,
        Err(error) => {
            err!("hanyeong: 실행 파일을 읽지 못했습니다: {error}");
            return false;
        }
    };
    stop(&domain);
    let Some(paths) = place(&home, me, &exe) else {
        return false;
    };
    if let Err(error) = write_agent(&paths, keys) {
        err!("hanyeong: 설치하지 못했습니다: {error}");
        return false;
    }
    clear_others(&home, me, &paths);
    sign(&home, &paths);
    if !quiet("launchctl", &["bootstrap", &domain, &paths.agent]) {
        err!(
            "hanyeong: 로그인 항목을 등록하지 못했습니다: {}",
            paths.agent
        );
        return false;
    }
    out!("설치했습니다: {}", paths.app);
    out!("로그: {}", paths.log);
    out!(
        "처음이면 손쉬운 사용 화면이 열립니다. 목록에서 hanyeong 을 켜면 10초 안에 메뉴바에 '한' 이 뜹니다."
    );
    true
}

pub fn uninstall() -> bool {
    let (Some(home), Some(domain)) = (home(), domain()) else {
        err!("hanyeong: 홈 폴더나 사용자 번호를 알 수 없습니다");
        return false;
    };
    let Some(me) = me(&home) else {
        err!("hanyeong: 홈 폴더의 주인을 알 수 없습니다: {home}");
        return false;
    };
    stop(&domain);
    let agent = Paths::under(&home).agent;
    let mut done = match remove_file(&agent) {
        Ok(()) => {
            out!("지웠습니다: {agent}");
            true
        }
        Err(error) => {
            err!("hanyeong: 지우지 못했습니다: {agent}: {error}");
            false
        }
    };
    for paths in install::candidates(&home) {
        let found = found(&paths, me);
        if !install::removable(found) {
            passing(&paths, found);
            continue;
        }
        match remove_dir(&paths.app) {
            Ok(()) => out!("지웠습니다: {}", paths.app),
            Err(error) => {
                err!("hanyeong: 지우지 못했습니다: {}: {error}", paths.app);
                done = false;
            }
        }
    }
    out!("접근성 목록의 항목은 남습니다. 지우려면: tccutil reset Accessibility {LABEL}");
    done
}
