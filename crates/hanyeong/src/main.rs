//! `hanyeong`: 누르는 순간 전환되는 Mac 한영 키.
//!
//!   hanyeong run     [--key right-command] [--target f19]   한영 키를 켜고, 끝날 때 되돌린다
//!   hanyeong status  [--key …] [--target …]                 지금 상태를 보여 준다
//!   hanyeong restore [--key …] [--target …]                 비정상 종료로 남은 설정을 되돌린다
//!   hanyeong install [--key …] [--target …]                 /Applications 에 앱을 만들고 로그인할 때 켜지게 한다
//!   hanyeong uninstall                                      멈추고(스스로 되돌린다) 설치한 것을 지운다
//!   hanyeong probe   [--mode switch|passthrough|react] [--count 20] [--hold-ms 30] [--gap-ms 200]
//!                                                           돌고 있는 한영 도구의 지연을 잰다
//!
//! Finder·Spotlight·Launchpad 로 `hanyeong.app` 을 열면, 돌고 있지 않을 때 `install` 이 등록한 로그인
//! 항목을 켠다. 터미널에서 낱말 없이 띄우면 사용법을 보인다.
//!
//! 메뉴바에서 키보드 설정 창을 열거나 일시정지·종료할 수 있다.
//! 종료 코드: 0 정상, 1 실행 실패, 2 사용법 오류.
#![cfg(target_os = "macos")]
#![forbid(unsafe_code)]

/// 표준 출력에 한 줄 쓴다. 받는 쪽이 먼저 닫혔으면(`hanyeong status | head -1`) 그 줄은 버린다.
/// `println!` 은 그때 패닉하고, 릴리스 빌드는 `panic = "abort"` 라 `run` 이 키 매핑과 단축키를
/// 되돌리지 못한 채 끝난다. 이 크레이트에서는 `println!`·`eprintln!` 대신 이것들을 쓴다.
macro_rules! out {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}

/// `out!` 의 표준 오류 판.
macro_rules! err {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod app;
mod install;
mod layouts;
mod opened;
mod report;
mod rivals;

use std::process::ExitCode;

use hanyeong_core::args::{self, Command};

const USAGE: &str = "사용법: hanyeong <run|status|restore|install|uninstall|probe|version> [옵션]
  run|status|restore|install  [--key right-command|right-option|right-control|caps-lock] [--target f13..f20]
  run                         [--diagnostics] 일반 키 대기와 한영 이벤트 전송 시간 통계 (기본 꺼짐)
  run|status|install          [--keyboard 모델ID,물리키=역할,...] (모델마다 한 번)
    모델은 internal(내장) 또는 제조사:제품 번호(16진수). 역할은 키 이름, hangul 또는 fn.
    fn을 누른 채 1~9, 0, -, =을 누르면 F1~F12로 입력합니다.
    예: --keyboard internal,left-control=caps-lock,caps-lock=left-control
    예: --keyboard 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option,right-control=fn
  probe                       [--mode switch|passthrough|react] [--target f13..f20] [--count N] [--hold-ms N] [--gap-ms N]";
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let bundle = std::env::var(hanyeong_core::opened::BUNDLE_ENV).ok();
    if hanyeong_core::opened::by_launch_services(
        words.iter().map(String::as_str),
        bundle.as_deref(),
    ) {
        return exit(opened::open());
    }
    let command = match args::parse(words.iter().map(String::as_str)) {
        Ok(command) => command,
        Err(error) => {
            err!("hanyeong: {error}\n{USAGE}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let done = match command {
        Command::Run { keys, diagnostics } => app::run(keys, diagnostics),
        Command::Status(keys) => report::status(keys),
        Command::Restore(keys) => app::restore(keys),
        Command::Probe(probe) => report::probe(probe),
        Command::Install(keys) => install::install(keys),
        Command::Uninstall => install::uninstall(),
        Command::Help => {
            out!("{USAGE}");
            let names: Vec<_> = hanyeong_core::keyboard::catalog()
                .map(|(name, _)| name)
                .collect();
            out!("키 이름 (한영 전환용 대상 F 키 제외): {}", names.join(", "));
            true
        }
        Command::Version => {
            out!("hanyeong {}", env!("CARGO_PKG_VERSION"));
            true
        }
    };
    exit(done)
}

fn exit(done: bool) -> ExitCode {
    if done {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
