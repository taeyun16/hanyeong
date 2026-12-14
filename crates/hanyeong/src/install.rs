//! `install` 과 `uninstall`: `/Applications/hanyeong.app`을 만들고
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

// bootout 성공 직후에도 launchd가 SIGTERM을 처리하는 이전 앱을 잠시 보유할 수 있다.
// 같은 이름의 bootstrap과 복구가 함께 실패하지 않도록 등록 해제를 확인한다.
const UNLOAD_POLLS: usize = 50;

fn wait_for_unload(mut loaded: impl FnMut() -> bool, mut wait: impl FnMut()) {
    for _ in 0..UNLOAD_POLLS {
        if !loaded() {
            return;
        }
        wait();
    }
}

/// 돌고 있으면 멈춘다. 멈출 때 `run` 이 매핑과 단축키를 스스로 되돌린다.
fn stop(domain: &str) -> bool {
    let service = format!("{domain}/{LABEL}");
    let stopped = quiet("launchctl", &["bootout", &service]);
    if stopped {
        wait_for_unload(
            || quiet("launchctl", &["print", &service]),
            || std::thread::sleep(std::time::Duration::from_millis(100)),
        );
    }
    // 권한 안내를 새로 하도록 지난 표시를 지운다.
    quiet("defaults", &["delete", LABEL, "trust.prompted"]);
    stopped
}

fn remove_dir(path: &str) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

pub(crate) fn remove_file(path: &str) -> io::Result<()> {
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

/// 대상과 같은 볼륨에 새 파일과 이전 버전을 따로 보관한다.
pub(crate) struct Staged<'a> {
    dest: &'a str,
    dir: String,
    pub(crate) new: String,
    cleanup: fn(&str) -> io::Result<()>,
}

impl<'a> Staged<'a> {
    pub(crate) fn prepare(
        dest: &'a str,
        name: &str,
        cleanup: fn(&str) -> io::Result<()>,
    ) -> io::Result<Self> {
        let dir = format!("{dest}.install-{}", std::process::id());
        fs::create_dir(&dir)?;
        Ok(Self {
            dest,
            new: format!("{dir}/{name}"),
            dir,
            cleanup,
        })
    }

    fn replace(&self, next: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        let backup = format!("{}/old", self.dir);
        let had_old = match fs::rename(self.dest, &backup) {
            Ok(()) => true,
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => return Err(e),
        };
        let result = fs::rename(&self.new, self.dest).and_then(|()| {
            next().inspect_err(|_| {
                if let Err(e) = fs::rename(self.dest, &self.new) {
                    err!(
                        "hanyeong: 새 설치본을 치우지 못했습니다: {}: {e}",
                        self.dest
                    );
                }
            })
        });
        if had_old {
            if result.is_err() {
                if let Err(e) = fs::rename(&backup, self.dest) {
                    err!("hanyeong: 이전 설치본을 복원하지 못했습니다: {backup}: {e}");
                }
            } else if let Err(e) = (self.cleanup)(&backup) {
                err!("hanyeong: 이전 설치본을 지우지 못했습니다: {backup}: {e}");
            }
        }
        result
    }
}

impl Drop for Staged<'_> {
    fn drop(&mut self) {
        let _ = (self.cleanup)(&self.new);
        // 복원에 실패해 old 가 남았다면 상위 폴더도 보존한다.
        let _ = fs::remove_dir(&self.dir);
    }
}

/// 새 번들과 로그인 항목을 모두 준비한 뒤에만 기존 로그인 항목을 멈춘다.
fn place(
    home: &str,
    domain: &str,
    me: u32,
    paths: &Paths,
    exe: &[u8],
    mut keys: Keys,
) -> io::Result<()> {
    let existing = found(paths, me);
    if install::spot(existing) == Spot::Refuse {
        passing(paths, existing);
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "다른 앱과 이름이 겹칩니다",
        ));
    }
    crate::layouts::load(home, &mut keys)?;
    let dest = crate::layouts::path(home);
    let settings = crate::layouts::prepare(home, &keys, &dest)?;
    let app = Staged::prepare(&paths.app, "hanyeong.app", remove_dir)?;
    let staged = Paths::with_apps(home, &app.dir);
    write_bundle(&staged, exe)?;
    sign(home, &staged)?;
    fs::create_dir_all(&paths.agents)?;
    fs::create_dir_all(&paths.logs)?;
    if fs::symlink_metadata(&paths.agent).is_ok_and(|m| !m.is_file()) {
        return Err(io::Error::other(
            "로그인 항목 경로에 일반 파일이 아닌 항목이 있습니다",
        ));
    }
    let agent = Staged::prepare(&paths.agent, "new", remove_file)?;
    fs::write(&agent.new, install::launch_agent(paths, keys))?;
    if found(paths, me) != existing {
        return Err(io::Error::other("설치 중 대상 앱이 바뀌었습니다"));
    }
    let start = || {
        let status = Command::new("/bin/launchctl")
            .args(["bootstrap", domain, &paths.agent])
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "로그인 항목을 등록하지 못했습니다 (launchctl {status}). 로그인한 사용자의 터미널에서 다시 설치하세요"
            )));
        }
        Ok(())
    };
    let stopped = stop(domain);
    let result = app.replace(|| agent.replace(|| settings.replace(start)));
    if result.is_err() && stopped && start().is_err() {
        err!(
            "hanyeong: 이전 로그인 항목을 다시 켜지 못했습니다: {}",
            paths.agent
        );
    }
    result
}

fn write_bundle(paths: &Paths, exe: &[u8]) -> io::Result<()> {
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
fn sign(home: &str, paths: &Paths) -> io::Result<()> {
    let identity = local_identity(home);
    let with = identity.as_deref().unwrap_or("-");
    let signed = quiet(
        "codesign",
        &["--force", "--sign", with, "--identifier", LABEL, &paths.app],
    );
    match (signed, identity.is_some()) {
        (false, _) => {
            return Err(io::Error::other("서명하지 못했습니다(codesign)"));
        }
        (true, true) => {
            out!("전용 인증서로 서명했습니다. 새 버전을 설치해도 접근성 권한이 남습니다.")
        }
        (true, false) => out!(
            "임시 서명입니다. 새 버전을 설치하면 접근성 권한을 다시 줘야 할 수 있습니다(README 의 \"권한 유지하기\")."
        ),
    }
    Ok(())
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
    let paths = Paths::under(&home);
    if let Err(error) = place(&home, &domain, me, &paths, &exe, keys) {
        err!("hanyeong: 설치하지 못했습니다: {}: {error}", paths.app);
        if matches!(
            error.kind(),
            io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
        ) {
            err!("hanyeong: /Applications 와 사용자 Library 폴더의 쓰기 권한을 확인하세요.");
        }
        return false;
    }
    let legacy = Paths::legacy(&home);
    // ~/Applications 자체가 /Applications 를 가리키는 경우에는 같은 앱이다.
    if install::removable(found(&legacy, me))
        && let (Ok(old), Ok(new)) = (fs::metadata(&legacy.app), fs::metadata(&paths.app))
        && (old.dev(), old.ino()) != (new.dev(), new.ino())
    {
        match remove_dir(&legacy.app) {
            Ok(()) => out!("예전 자리의 앱을 지웠습니다: {}", legacy.app),
            Err(error) => err!(
                "hanyeong: 예전 자리의 앱을 지우지 못했습니다: {}: {error}",
                legacy.app
            ),
        }
    }
    out!("설치했습니다: {}", paths.app);
    out!("로그: {}", paths.log);
    out!(
        "시스템 설정 → 개인정보 보호 및 보안 → 기기 제어 및 데이터 접근(일부 버전은 손쉬운 사용)에서 \
         hanyeong을 켜 주세요. 메뉴바에는 한글일 때 '한', 영문일 때 'A', 언어를 확인할 수 없을 때 '↔'가 나타납니다."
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
    for paths in [Paths::under(&home), Paths::legacy(&home)] {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str, test: impl FnOnce(&str) -> io::Result<()>) -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("hanyeong-{name}-{}", std::process::id()));
        fs::create_dir(&root)?;
        let result = test(&root.to_string_lossy());
        fs::remove_dir_all(root)?;
        result
    }

    #[test]
    fn bootout_may_return_before_the_service_disappears() {
        let mut waits = 0;
        let mut registered = [true, true, true, false].into_iter();
        wait_for_unload(|| registered.next().unwrap_or(false), || waits += 1);
        assert_eq!(waits, 3);
        wait_for_unload(|| false, || waits += 1);
        assert_eq!(waits, 3);
        let mut timeout = 0;
        wait_for_unload(|| true, || timeout += 1);
        assert_eq!(timeout, UNLOAD_POLLS);
    }

    #[test]
    fn blocked_global_destination_preserves_the_home_bundle_and_agent() -> io::Result<()> {
        fixture("blocked", |home| {
            let legacy = Paths::legacy(home);
            fs::create_dir_all(&legacy.macos)?;
            fs::write(&legacy.info_plist, install::info_plist("0.1.3"))?;
            fs::create_dir_all(&legacy.agents)?;
            fs::write(&legacy.agent, "old")?;
            let apps = format!("{home}/system");
            fs::create_dir(&apps)?;
            let system = Paths::with_apps(home, &apps);
            fs::write(&system.app, "other")?;
            let result = place(
                home,
                "test",
                fs::metadata(home)?.uid(),
                &system,
                &[],
                Keys::default(),
            );
            assert_eq!(
                result.err().map(|e| e.kind()),
                Some(io::ErrorKind::AlreadyExists)
            );
            assert_eq!(fs::read_to_string(&legacy.agent)?, "old");
            assert_eq!(
                fs::read_to_string(&legacy.info_plist)?,
                install::info_plist("0.1.3")
            );
            assert_eq!(fs::read_to_string(&system.app)?, "other");
            Ok(())
        })
    }

    #[test]
    fn failed_registration_rolls_back_both_replacements() -> io::Result<()> {
        fixture("rollback", |dir| {
            let app = format!("{dir}/app");
            let agent = format!("{dir}/agent");
            let bundle = Staged::prepare(&app, "hanyeong.app", remove_dir)?;
            let plist = Staged::prepare(&agent, "new", remove_file)?;
            fs::create_dir(&app)?;
            fs::write(format!("{app}/old"), "old")?;
            fs::create_dir(&bundle.new)?;
            fs::write(&agent, "old")?;
            fs::write(&plist.new, "new")?;
            let result = bundle.replace(|| {
                plist.replace(|| {
                    assert_eq!(fs::read_to_string(&agent)?, "new");
                    Err(io::Error::other("bootstrap"))
                })
            });
            assert!(result.is_err());
            assert_eq!(fs::read_to_string(&agent)?, "old");
            assert_eq!(fs::read_to_string(format!("{app}/old"))?, "old");
            bundle.replace(|| plist.replace(|| Ok(())))?;
            assert_eq!(fs::read_to_string(&agent)?, "new");
            assert!(!std::path::Path::new(&format!("{app}/old")).exists());
            Ok(())
        })
    }
}
