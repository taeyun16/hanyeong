//! 터미널에서 낱말 없이 띄우면 사용법을 보이고 2 로 끝난다. 로그인 항목을 켜지 않는다.
//!
//! 앱으로 연 경우(`__CFBundleIdentifier` 가 `dev.hanyeong`)는 여기서 시험하지 않는다. 실제 로그인
//! 항목을 켜기 때문이다. 그 판단은 `hanyeong_core::opened` 의 시험이 맡는다.
#![cfg(target_os = "macos")]

use std::process::{Command, Output};

fn run_without_words(bundle: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hanyeong"));
    match bundle {
        Some(bundle) => command.env("__CFBundleIdentifier", bundle),
        None => command.env_remove("__CFBundleIdentifier"),
    };
    command.output().expect("hanyeong 을 띄우지 못했습니다")
}

#[test]
fn no_words_from_a_terminal_print_the_usage() {
    for bundle in [Some("com.apple.Terminal"), None] {
        let output = run_without_words(bundle);
        assert_eq!(output.status.code(), Some(2), "{bundle:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("명령이 없습니다"), "{bundle:?}: {error}");
        assert!(error.contains("사용법: hanyeong"), "{bundle:?}: {error}");
    }
}
