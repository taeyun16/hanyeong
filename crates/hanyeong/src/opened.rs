//! Finder·Spotlight·Launchpad 로 `hanyeong.app` 을 열었을 때: 돌고 있지 않으면 로그인 항목을 띄운다.
//!
//! 무엇을 할지는 `hanyeong_core::opened` 가 정하고, 여기서는 둘러보고 `launchctl` 을 부르기만 한다.
//! LaunchServices 로 뜬 프로세스의 표준 출력·오류는 `/dev/null` 이라, 남길 말은 로그 파일에도 쓴다.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use hanyeong_core::install::{LABEL, Paths};
use hanyeong_core::opened::{self, Open, Seen};

use crate::install::{domain, home};
use crate::rivals;

const LAUNCHCTL: &str = "/bin/launchctl";

/// launchd 에 우리 LaunchAgent 가 올라 있는지. 없으면 `launchctl print` 가 113 으로 끝난다.
fn loaded(domain: &str) -> bool {
    Command::new(LAUNCHCTL)
        .args(["print", &format!("{domain}/{LABEL}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// 표준 오류와 로그 파일에 한 줄 남긴다.
fn note(log: Option<&File>, line: &str) {
    err!("{line}");
    if let Some(mut file) = log {
        let _ = writeln!(file, "{line}");
    }
}

/// `launchctl` 의 출력을 로그 파일로 보낸다. 파일이 없으면 버린다.
fn to_log(log: Option<&File>) -> Stdio {
    log.and_then(|file| file.try_clone().ok())
        .map_or_else(Stdio::null, Stdio::from)
}

pub fn open() -> bool {
    let (Some(home), Some(domain)) = (home(), domain()) else {
        err!("hanyeong: 홈 폴더나 사용자 번호를 알 수 없습니다");
        return false;
    };
    let paths = Paths::under(&home);
    let seen = Seen {
        agent_file: Path::new(&paths.agent).is_file(),
        agent_loaded: loaded(&domain),
        others: rivals::running("hanyeong"),
        rival: rivals::other_tool(),
    };
    let action = opened::decide(seen);
    if action == Open::Running {
        return true;
    }
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&paths.log)
        .ok();
    let log = log.as_ref();
    match action {
        Open::Running => return true,
        Open::Rival(name) => {
            note(
                log,
                &format!(
                    "hanyeong: 앱을 열었지만 {name} 이(가) 돌고 있어 켜지 않습니다. 함께 돌면 서로의 키를 주고받으므로 먼저 종료하세요"
                ),
            );
            return false;
        }
        Open::NotInstalled => {
            note(
                log,
                &format!(
                    "hanyeong: 앱을 열었지만 로그인 항목({})이 없어 켜지 않습니다. 터미널에서 hanyeong install 을 실행하세요",
                    paths.agent
                ),
            );
            return false;
        }
        Open::Kickstart | Open::Bootstrap => {}
    }
    let Some(words) = opened::launchctl(action, &domain, &paths.agent) else {
        return true;
    };
    note(
        log,
        &format!(
            "hanyeong: 앱을 열어 로그인 항목을 켭니다: launchctl {}",
            words.join(" ")
        ),
    );
    // 이 프로세스를 launchctl 로 바꾼다. 따로 띄우고 기다리면, 새로 뜬 `run` 이 아직 살아 있는 이
    // 프로세스를 다른 hanyeong 으로 세어 거부하고 1 로 끝난다.
    let error = Command::new(LAUNCHCTL)
        .args(&words)
        .stdin(Stdio::null())
        .stdout(to_log(log))
        .stderr(to_log(log))
        .exec();
    note(
        log,
        &format!("hanyeong: launchctl 을 부르지 못했습니다: {error}"),
    );
    false
}
