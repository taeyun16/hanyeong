//! Finder·Spotlight·Launchpad 로 `hanyeong.app` 을 열었을 때 할 일.
//!
//! LaunchServices 로 열면 실행 파일이 낱말 없이 뜬다. 터미널에서 낱말 없이 띄운 것과는
//! `__CFBundleIdentifier` 로 가른다. LaunchServices 는 연 앱의 번들 식별자를 넣고(`open` 으로 띄울
//! 때도 셸의 값을 덮어쓴다), 터미널에서 띄우면 그 터미널 앱의 식별자가 물려 내려온다. 표준 출력이
//! 터미널인지는 쓰지 않는다: `hanyeong > 파일` 이나 파이프로 띄운 것도 터미널이 아니다.
//!
//! 돌고 있지 않으면 `run` 을 이 프로세스에서 부르지 않고 `install` 이 등록한 LaunchAgent 를 띄운다.
//! 그래야 KeepAlive·로그 경로·인자가 `install` 이 정한 그대로다. 이미 돌고 있으면 두 번째 탭을
//! 띄우지 않는다.
//!
//! 여기서는 정하기만 한다. 프로세스를 세고 `launchctl` 을 부르는 일은 `hanyeong` 이 한다.

use crate::install::LABEL;

/// LaunchServices 가 띄운 프로세스에 연 앱의 번들 식별자를 넣는 환경 변수.
pub const BUNDLE_ENV: &str = "__CFBundleIdentifier";

/// LaunchServices 가 우리 앱을 열어 뜬 것인지 본다.
///
/// `words` 는 실행 파일 이름을 뺀 낱말, `bundle` 은 [`BUNDLE_ENV`] 의 값이다. 낱말이 있으면 그
/// 명령을 따르도록 거짓을 돌려준다. 예전 macOS 가 붙이던 `-psn_…` 는 낱말로 치지 않는다.
#[must_use]
pub fn by_launch_services<'a>(
    mut words: impl Iterator<Item = &'a str>,
    bundle: Option<&str>,
) -> bool {
    bundle == Some(LABEL) && words.all(|word| word.starts_with("-psn_"))
}

/// 앱을 열었을 때 둘러본 것.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seen {
    /// `install` 이 쓴 LaunchAgent 파일이 있다.
    pub agent_file: bool,
    /// launchd 에 그 LaunchAgent 가 올라 있다.
    pub agent_loaded: bool,
    /// 이 프로세스를 뺀, `hanyeong` 이라는 이름의 프로세스 수.
    pub others: usize,
    /// 함께 돌면 안 되는 도구 가운데 돌고 있는 것.
    pub rival: Option<&'static str>,
}

/// 앱을 열었을 때 할 일.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Open {
    /// hanyeong 이 이미 돌고 있다. 아무것도 하지 않는다.
    Running,
    /// 함께 돌면 안 되는 도구가 돌고 있다. 켜지 않는다.
    Rival(&'static str),
    /// LaunchAgent 가 없다. 켜지 않는다.
    NotInstalled,
    /// 올라 있는 LaunchAgent 를 지금 띄운다.
    Kickstart,
    /// LaunchAgent 를 launchd 에 올린다. `RunAtLoad` 라 올리면 뜬다.
    Bootstrap,
}

/// 둘러본 것으로 할 일을 정한다.
///
/// 무엇이든 hanyeong 이 돌고 있으면 띄우지 않는다. 띄우면 새 `run` 이 그것을 보고 거부해 1 로 끝나고,
/// launchd 가 10초마다 다시 띄운다. 함께 돌면 안 되는 도구가 돌 때도 같다.
#[must_use]
pub fn decide(seen: Seen) -> Open {
    if seen.others > 0 {
        Open::Running
    } else if let Some(name) = seen.rival {
        Open::Rival(name)
    } else if !seen.agent_file {
        Open::NotInstalled
    } else if seen.agent_loaded {
        Open::Kickstart
    } else {
        Open::Bootstrap
    }
}

/// 할 일을 하는 `launchctl` 의 낱말. 아무것도 띄우지 않는 일이면 `None`.
///
/// `domain` 은 사용자 도메인(`gui/<uid>`), `agent` 는 LaunchAgent 파일의 경로다.
#[must_use]
pub fn launchctl(open: Open, domain: &str, agent: &str) -> Option<Vec<String>> {
    match open {
        Open::Kickstart => Some(vec![String::from("kickstart"), format!("{domain}/{LABEL}")]),
        Open::Bootstrap => Some(vec![
            String::from("bootstrap"),
            String::from(domain),
            String::from(agent),
        ]),
        Open::Running | Open::Rival(_) | Open::NotInstalled => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(line: &str, bundle: Option<&str>) -> bool {
        by_launch_services(line.split_whitespace(), bundle)
    }

    // 2026-12-07 이 Mac(macOS 27.2)에서 `open` 으로 띄운 시험 번들이 받은 것: 낱말 없음(argc 1),
    // 표준 입출력 모두 터미널 아님, 부모 pid 1, `__CFBundleIdentifier` 는 그 번들의 식별자.
    #[test]
    fn opening_the_app_gives_no_words_and_our_bundle_id() {
        assert!(opened("", Some("dev.hanyeong")));
    }

    // 터미널에서 띄우면 그 터미널 앱의 식별자가 물려 내려온다. 이 세션의 셸에서 본 값과
    // Terminal.app 의 Info.plist 에 적힌 값.
    #[test]
    fn a_terminal_run_without_words_still_gets_the_usage() {
        assert!(!opened("", Some("com.anthropic.claudefordesktop")));
        assert!(!opened("", Some("com.apple.Terminal")));
        assert!(!opened("", None));
        assert!(!opened("", Some("")));
    }

    // LaunchAgent 는 `run` 과 키를 넘기고 `__CFBundleIdentifier` 가 없다(`ps -E` 로 본 dev.hanyeong).
    // `open -a hanyeong --args status` 처럼 낱말을 넘기면 그 명령을 따른다.
    #[test]
    fn words_mean_a_command_even_from_launch_services() {
        assert!(!opened("run --key right-command --target f19", None));
        assert!(!opened("status", Some("dev.hanyeong")));
        assert!(!opened("-psn_0_123 status", Some("dev.hanyeong")));
    }

    // 예전 macOS 는 Finder 로 연 앱에 `-psn_0_<번호>` 를 붙였다. 이 Mac 에서는 붙지 않았다.
    #[test]
    fn an_old_process_serial_number_argument_is_not_a_command() {
        assert!(opened("-psn_0_1234567", Some("dev.hanyeong")));
        assert!(!opened("-psn_0_1234567", Some("com.apple.Terminal")));
    }

    const QUIT_FROM_MENU: Seen = Seen {
        agent_file: true,
        agent_loaded: true,
        others: 0,
        rival: None,
    };

    // 2026-12-07 14:17:51 의 상태: 메뉴에서 종료해 0 으로 끝났고, LaunchAgent 는 올라 있다.
    #[test]
    fn after_quitting_from_the_menu_the_login_item_is_kicked() {
        assert_eq!(decide(QUIT_FROM_MENU), Open::Kickstart);
    }

    #[test]
    fn a_running_hanyeong_is_left_alone() {
        for others in [1, 2] {
            assert_eq!(
                decide(Seen {
                    others,
                    ..QUIT_FROM_MENU
                }),
                Open::Running
            );
            assert_eq!(
                decide(Seen {
                    others,
                    agent_file: false,
                    agent_loaded: false,
                    rival: Some("gksdud"),
                }),
                Open::Running
            );
        }
    }

    // 켜 봐야 `run` 이 거부하고 1 로 끝나, launchd 가 10초마다 다시 띄우게 된다.
    #[test]
    fn a_rival_keeps_it_off() {
        assert_eq!(
            decide(Seen {
                rival: Some("gksdud"),
                ..QUIT_FROM_MENU
            }),
            Open::Rival("gksdud")
        );
    }

    #[test]
    fn an_unloaded_login_item_is_loaded() {
        assert_eq!(
            decide(Seen {
                agent_loaded: false,
                ..QUIT_FROM_MENU
            }),
            Open::Bootstrap
        );
    }

    // 파일이 없으면 `install` 이 정한 인자·로그 경로를 알 수 없다. launchd 에 남아 있어도 띄우지 않는다.
    #[test]
    fn without_the_login_item_file_nothing_is_started() {
        for agent_loaded in [true, false] {
            assert_eq!(
                decide(Seen {
                    agent_file: false,
                    agent_loaded,
                    ..QUIT_FROM_MENU
                }),
                Open::NotInstalled
            );
        }
    }

    #[test]
    fn launchctl_starts_only_our_login_item() {
        let agent = "/Users/me/Library/LaunchAgents/dev.hanyeong.plist";
        assert_eq!(
            launchctl(Open::Kickstart, "gui/501", agent),
            Some(vec![
                String::from("kickstart"),
                String::from("gui/501/dev.hanyeong")
            ])
        );
        assert_eq!(
            launchctl(Open::Bootstrap, "gui/501", agent),
            Some(vec![
                String::from("bootstrap"),
                String::from("gui/501"),
                String::from(agent)
            ])
        );
        for open in [Open::Running, Open::Rival("gksdud"), Open::NotInstalled] {
            assert_eq!(launchctl(open, "gui/501", agent), None);
        }
    }
}
