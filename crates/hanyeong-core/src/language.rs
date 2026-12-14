//! 입력 소스와 자체 입력기의 실제 모드를 구별한다. 전환 키 횟수로 언어를 추정하지 않는다.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Unknown,
    Korean,
    English,
}

impl Language {
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Korean => "한",
            Self::English => "A",
            Self::Unknown => "↔",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Korean => "한영, 한글",
            Self::English => "한영, 영문",
            Self::Unknown => "한영, 입력 언어 미확인",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    System(Language),
    Lab,
}

impl Source {
    #[must_use]
    pub fn identify(id: &str, bundle: &str) -> Self {
        match id {
            "dev.hanyeong.inputmethod.Lab" if bundle == id => Self::Lab,
            "com.apple.keylayout.ABC" | "com.apple.keylayout.US" => Self::System(Language::English),
            "com.apple.inputmethod.Korean.2SetKorean" => Self::System(Language::Korean),
            _ => Self::System(Language::Unknown),
        }
    }

    /// 자체 입력기의 늦은 알림은 다른 소스에 영향을 주지 않는다.
    #[must_use]
    pub fn display(self, mode: &str) -> Language {
        match self {
            Self::System(language) => language,
            Self::Lab => match mode {
                "ko" => Language::Korean,
                "en" => Language::English,
                _ => Language::Unknown,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_ignores_late_input_method_notifications() {
        let abc = Source::identify("com.apple.keylayout.ABC", "");
        let korean = Source::identify("com.apple.inputmethod.Korean.2SetKorean", "");
        assert_eq!(abc.display("ko").title(), "A");
        assert_eq!(korean.display("en").title(), "한");
        assert_eq!(Source::identify("other", "").display("en").title(), "↔");
    }

    #[test]
    fn lab_needs_both_ids_and_an_active_session() {
        let id = "dev.hanyeong.inputmethod.Lab";
        assert_ne!(Source::identify(id, "other"), Source::Lab);
        let lab = Source::identify(id, id);
        assert_eq!(lab.display("").title(), "↔");
        assert_eq!(lab.display("ko").title(), "한");
        assert_eq!(lab.display("en").title(), "A");
        assert_eq!(lab.display("idle").title(), "↔");
        assert_eq!(lab.display("invalid"), Language::Unknown);
    }
}
