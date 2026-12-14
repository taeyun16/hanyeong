//! 내장·외장 키보드의 물리 키를 모델마다 설정한다. 키캡 배열은 제조사 번호로 추측하지 않는다.

use core::fmt;

use crate::args::Keys;
use crate::mapping::{MAX_MAPPINGS, Pair};

pub const MAX_PROFILES: usize = 64;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct Model {
    pub vendor: u16,
    pub product: u16,
}

impl fmt::Display for Model {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{:04x}:{:04x}", self.vendor, self.product)
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Location {
    Internal,
    External,
    Unknown,
}

impl Location {
    /// 외장 기기는 Built-In 속성 자체가 없는 경우가 있다(REALFORCE_2).
    #[must_use]
    pub fn detect(built_in: Option<bool>, transport: &str) -> Self {
        match (built_in, transport) {
            (Some(true), _) | (_, "SPI" | "I2C") => Self::Internal,
            (Some(false), _) | (_, "USB" | "Bluetooth" | "Bluetooth Low Energy") => Self::External,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct Device {
    pub location: Location,
    pub model: Option<Model>,
}

/// ID가 불분명한 외장 기기에는 개별 규칙을 적용하지 않는다.
#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Scope {
    Internal,
    External(Model),
}

impl Device {
    #[must_use]
    pub fn scope(self) -> Option<Scope> {
        match (self.location, self.model) {
            (Location::Internal, _) => Some(Scope::Internal),
            (Location::External, Some(m)) if m.vendor != 0 && m.product != 0 => {
                Some(Scope::External(m))
            }
            _ => None,
        }
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Internal => f.write_str("internal"),
            Self::External(m) => m.fmt(f),
        }
    }
}

impl Scope {
    fn parse(text: &str) -> Option<Self> {
        fn id(text: &str) -> Option<u16> {
            if text.len() > 4 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            u16::from_str_radix(text, 16).ok().filter(|n| *n != 0)
        }
        if text == "internal" {
            return Some(Self::Internal);
        }
        let (vendor, product) = text.split_once(':')?;
        Some(Self::External(Model {
            vendor: id(vendor)?,
            product: id(product)?,
        }))
    }
}

const PAGE: u64 = 0x7_0000_0000;
const LEFT_ALT: u64 = PAGE | 0xe2;
const LEFT_WIN: u64 = PAGE | 0xe3;
const RIGHT_ALT: u64 = PAGE | 0xe6;
const RIGHT_WIN: u64 = PAGE | 0xe7;

// HID Keyboard/Keypad 페이지에서 연속된 구간들. CLI와 편집기가 같은 이름을 쓴다.
const GROUPS: &[(u64, &[&str])] = &[
    (
        0xe0,
        &[
            "left-control",
            "left-shift",
            "left-alt",
            "left-win",
            "right-control",
            "right-shift",
            "right-alt",
            "right-win",
        ],
    ),
    (
        0x04,
        &[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
            "r", "s", "t", "u", "v", "w", "x", "y", "z",
        ],
    ),
    (
        0x1e,
        &[
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "7",
            "8",
            "9",
            "0",
            "return",
            "escape",
            "backspace",
            "tab",
            "space",
            "minus",
            "equal",
            "left-bracket",
            "right-bracket",
            "backslash",
            "non-us-hash",
            "semicolon",
            "quote",
            "grave",
            "comma",
            "period",
            "slash",
            "caps-lock",
        ],
    ),
    (
        0x3a,
        &[
            "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12",
        ],
    ),
    (
        0x46,
        &[
            "print-screen",
            "scroll-lock",
            "pause",
            "insert",
            "home",
            "page-up",
            "delete",
            "end",
            "page-down",
            "right",
            "left",
            "down",
            "up",
        ],
    ),
    (
        0x53,
        &[
            "num-lock",
            "pad-divide",
            "pad-multiply",
            "pad-minus",
            "pad-plus",
            "pad-enter",
            "pad-1",
            "pad-2",
            "pad-3",
            "pad-4",
            "pad-5",
            "pad-6",
            "pad-7",
            "pad-8",
            "pad-9",
            "pad-0",
            "pad-dot",
            "non-us-backslash",
            "menu",
        ],
    ),
    (
        0x67,
        &[
            "pad-equal",
            "f13",
            "f14",
            "f15",
            "f16",
            "f17",
            "f18",
            "f19",
            "f20",
            "f21",
            "f22",
            "f23",
            "f24",
        ],
    ),
    (0x90, &["lang1", "lang2"]),
];

pub fn catalog() -> impl Iterator<Item = (&'static str, u64)> {
    GROUPS
        .iter()
        .flat_map(|&(start, names)| names.iter().copied().zip((PAGE | start)..))
}

#[must_use]
pub fn key_name(usage: u64) -> Option<&'static str> {
    catalog()
        .find(|(_, code)| *code == usage)
        .map(|(name, _)| name)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Destination {
    Key(u64),
    Hangul,
    Fn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Assignment {
    src: u64,
    role: &'static str,
    dst: Destination,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub scope: Scope,
    assignments: Vec<Assignment>,
}

impl Profile {
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        let (scope, rules) = word.split_once(',')?;
        let scope = Scope::parse(scope)?;
        let mut assignments = Vec::<Assignment>::new();
        for rule in rules.split(',') {
            let (key, role) = rule.split_once('=')?;
            let (_, src) = catalog().find(|(name, _)| *name == key)?;
            if assignments.len() >= MAX_MAPPINGS || assignments.iter().any(|a| a.src == src) {
                return None;
            }
            let left = !key.starts_with("right-");
            let (role, dst) = match role {
                "command" => (
                    "command",
                    Destination::Key(if left { LEFT_WIN } else { RIGHT_WIN }),
                ),
                "option" => (
                    "option",
                    Destination::Key(if left { LEFT_ALT } else { RIGHT_ALT }),
                ),
                "hangul" if !assignments.iter().any(|a| a.dst == Destination::Hangul) => {
                    ("hangul", Destination::Hangul)
                }
                "fn" if !assignments.iter().any(|a| a.dst == Destination::Fn) => {
                    ("fn", Destination::Fn)
                }
                _ => {
                    let (name, code) = catalog().find(|(name, _)| *name == role)?;
                    (name, Destination::Key(code))
                }
            };
            assignments.push(Assignment { src, role, dst });
        }
        Some(Self { scope, assignments })
    }

    fn uses(&self, usage: u64) -> bool {
        self.assignments
            .iter()
            .any(|a| a.src == usage || a.dst == Destination::Key(usage))
    }

    fn fn_source(&self) -> Option<u64> {
        self.assignments
            .iter()
            .find(|a| a.dst == Destination::Fn)
            .map(|a| a.src)
    }

    /// 같은 모델의 기존 규칙은 편집한 프로필로 대체된다. 신호는 세션 전체가 공유한다.
    #[must_use]
    pub fn fn_conflict(&self, keys: &Keys) -> bool {
        let signal = keys.target.fn_signal().usage();
        let uses = self.uses(signal);
        let mut others = keys.profiles.iter().filter(|p| p.scope != self.scope);
        let layer = self.fn_source().is_some();
        (layer && uses)
            || others.any(|p| (layer && p.uses(signal)) || (uses && p.fn_source().is_some()))
    }

    #[must_use]
    pub fn valid_for(&self, keys: &Keys) -> bool {
        let explicit = self
            .assignments
            .iter()
            .any(|a| a.dst == Destination::Hangul);
        !self.uses(keys.target.usage())
            && !self.fn_conflict(keys)
            && (explicit
                || (self.assignments.len() < MAX_MAPPINGS
                    && !self
                        .assignments
                        .iter()
                        .any(|a| a.src == keys.source.usage())))
    }

    #[must_use]
    pub fn is_default(&self, keys: &Keys) -> bool {
        matches!(self.assignments.as_slice(), [a] if a.src == keys.source.usage() && a.dst == Destination::Hangul)
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.scope)?;
        for a in &self.assignments {
            write!(out, ",{}={}", key_name(a.src).ok_or(fmt::Error)?, a.role)?;
        }
        Ok(())
    }
}

impl Keys {
    #[must_use]
    pub fn mappings(&self, device: Device) -> Vec<Pair> {
        self.layout(device.scope())
    }

    /// 숫자열 Fn이 지정된 모델이 없으면 연결된 기기를 따로 확인할 필요가 없다.
    #[must_use]
    pub fn has_fn(&self) -> bool {
        self.profiles.iter().any(|p| p.fn_source().is_some())
    }

    #[must_use]
    pub fn fn_mapping(&self, scope: Scope) -> Option<Pair> {
        let src = self
            .profiles
            .iter()
            .find(|p| p.scope == scope)?
            .fn_source()?;
        Some(Pair {
            src,
            dst: self.target.fn_signal().usage(),
        })
    }

    /// 한영 키를 먼저 두고 모든 키를 최종 대상으로 바로 변환한다.
    #[must_use]
    pub fn layout(&self, scope: Option<Scope>) -> Vec<Pair> {
        let profile = self.profiles.iter().find(|p| Some(p.scope) == scope);
        let rules = profile.map_or(&[][..], |p| p.assignments.as_slice());
        let src = rules
            .iter()
            .find(|a| a.dst == Destination::Hangul)
            .map_or(self.source.usage(), |a| a.src);
        let mut pairs = vec![Pair {
            src,
            dst: self.target.usage(),
        }];
        for a in rules {
            let dst = match a.dst {
                Destination::Hangul => continue,
                Destination::Fn => self.target.fn_signal().usage(),
                Destination::Key(code) => code,
            };
            if dst != a.src {
                pairs.push(Pair { src: a.src, dst });
            }
        }
        pairs
    }

    /// 편집기에는 상속한 한영 키와 좌우 구분이 있는 실제 대상 이름을 넘긴다.
    #[must_use]
    pub fn editor_rules(&self, scope: Scope) -> String {
        let mut text = String::new();
        let trigger = self.fn_mapping(scope);
        for pair in self.layout(Some(scope)) {
            let Some(src) = key_name(pair.src) else {
                continue;
            };
            let dst = if pair.dst == self.target.usage() {
                "hangul"
            } else if Some(pair) == trigger {
                "fn"
            } else if let Some(name) = key_name(pair.dst) {
                name
            } else {
                continue;
            };
            if !text.is_empty() {
                text.push(',');
            }
            text.push_str(&format!("{src}={dst}"));
        }
        text
    }

    #[must_use]
    pub fn encode(&self) -> String {
        let mut text = String::from("hanyeong-keyboards-v1\n");
        for profile in &self.profiles {
            text.push_str(&format!("{profile}\n"));
        }
        text
    }

    /// 명시적으로 받은 CLI 값이 해당 모델의 저장값보다 우선한다.
    pub fn merge_saved(&mut self, text: &str) -> Result<(), &'static str> {
        let mut lines = text.lines();
        if lines.next() != Some("hanyeong-keyboards-v1") {
            return Err("알 수 없는 키보드 설정 버전입니다");
        }
        let mut stored = Vec::<Profile>::new();
        for line in lines {
            let p = Profile::parse(line).ok_or("키보드 설정 형식이 잘못됐습니다")?;
            if stored.len() >= MAX_PROFILES || stored.iter().any(|other| other.scope == p.scope) {
                return Err("모델 설정이 중복되거나 너무 많습니다");
            }
            stored.push(p);
        }
        stored.retain(|p| !self.profiles.iter().any(|cli| cli.scope == p.scope));
        if stored.len().saturating_add(self.profiles.len()) > MAX_PROFILES {
            return Err("모델 설정이 너무 많습니다");
        }
        let before = self.profiles.len();
        self.profiles.extend(stored);
        if self.profiles.iter().any(|p| !p.valid_for(self)) {
            self.profiles.truncate(before);
            return Err("저장된 모델 설정과 한영 키 또는 예약 F 키가 충돌합니다");
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{self, Command};
    use crate::install::{Paths, launch_agent};

    const REALFORCE: Device = Device {
        model: Some(Model {
            vendor: 2220,
            product: 769,
        }),
        location: Location::External,
    };
    const RULE: &str =
        "08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option";

    #[test]
    fn service_properties_distinguish_the_mac_and_bluetooth_keyboard() {
        assert_eq!(
            Location::detect(None, "Bluetooth Low Energy"),
            Location::External
        );
        assert_eq!(Location::detect(Some(true), "SPI"), Location::Internal);
        assert_eq!(Location::detect(Some(true), "USB"), Location::Internal);
        assert_eq!(Location::detect(None, ""), Location::Unknown);
    }

    #[test]
    fn external_windows_keys_map_directly_and_leave_the_mac_alone() -> Result<(), &'static str> {
        let Ok(Command::Install(keys)) =
            args::parse(["install", "--keyboard", RULE, "--target", "f18"].into_iter())
        else {
            return Err("expected a valid install");
        };
        assert_eq!(
            keys.mappings(REALFORCE),
            [
                Pair {
                    src: RIGHT_ALT,
                    dst: 0x7_0000_006d
                },
                Pair {
                    src: LEFT_ALT,
                    dst: LEFT_WIN
                },
                Pair {
                    src: LEFT_WIN,
                    dst: LEFT_ALT
                },
                Pair {
                    src: RIGHT_WIN,
                    dst: RIGHT_ALT
                },
            ]
        );
        for device in [
            Device {
                location: Location::Internal,
                ..REALFORCE
            },
            Device {
                location: Location::Unknown,
                ..REALFORCE
            },
            Device {
                model: None,
                ..REALFORCE
            },
            Device {
                model: Some(Model {
                    vendor: 2220,
                    product: 770,
                }),
                ..REALFORCE
            },
        ] {
            assert_eq!(
                keys.mappings(device),
                [Pair {
                    src: RIGHT_WIN,
                    dst: 0x7_0000_006d
                }]
            );
        }
        let mut loaded = Keys {
            target: keys.target,
            ..Keys::default()
        };
        loaded.merge_saved(&keys.encode())?;
        assert_eq!(loaded, keys);
        let agent = launch_agent(&Paths::under("/Users/me"), keys);
        assert!(!agent.contains("--keyboard"));
        Ok(())
    }

    #[test]
    fn separate_models_can_change_one_side_and_inherit_the_global_key() -> Result<(), &'static str>
    {
        let Ok(Command::Run{keys,..}) = args::parse("run --keyboard 8AC:301,left-alt=command --keyboard 1234:5678,right-win=option,right-alt=command --key caps-lock".split_whitespace()) else {
            return Err("expected run");
        };
        let caps = Pair {
            src: 0x7_0000_0039,
            dst: 0x7_0000_006e,
        };
        assert_eq!(
            keys.mappings(REALFORCE),
            [
                caps,
                Pair {
                    src: LEFT_ALT,
                    dst: LEFT_WIN
                }
            ]
        );
        let other = Device {
            model: Some(Model {
                vendor: 0x1234,
                product: 0x5678,
            }),
            ..REALFORCE
        };
        assert_eq!(
            keys.mappings(other),
            [
                caps,
                Pair {
                    src: RIGHT_WIN,
                    dst: RIGHT_ALT
                },
                Pair {
                    src: RIGHT_ALT,
                    dst: RIGHT_WIN
                }
            ]
        );
        Ok(())
    }

    #[test]
    fn invalid_or_ambiguous_profiles_are_rejected_before_installing() {
        for rule in [
            "08ac:0301",
            "0:301,right-alt=hangul",
            "xxxx:0301,right-alt=hangul",
            "08ac:0301,right-win=option",
            "08ac:0301,right-alt=hangul,left-alt=hangul",
            "08ac:0301,left-alt=option,left-alt=command",
            "08ac:0301,right-alt=shift",
            "08ac:0301,unknown=hangul",
            "08ac:0301,a=f19",
            "08ac:0301,right-alt=hangul,",
        ] {
            assert!(
                args::parse(["install", "--keyboard", rule].into_iter()).is_err(),
                "{rule}"
            );
        }
        assert!(
            args::parse(
                [
                    "install",
                    "--keyboard",
                    RULE,
                    "--keyboard",
                    "8AC:301,left-alt=command"
                ]
                .into_iter()
            )
            .is_err()
        );
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    use crate::args::{Command, parse};

    #[test]
    fn fn_signal_follows_target_and_round_trips_per_model() -> Result<(), &'static str> {
        for (target, signal) in [("f19", 0x6f), ("f20", 0x6e)] {
            let Ok(Command::Run { keys, .. }) = parse(
                [
                    "run",
                    "--keyboard",
                    "08ac:0301,right-alt=hangul,right-control=fn",
                    "--target",
                    target,
                ]
                .into_iter(),
            ) else {
                return Err("run");
            };
            let scope = Scope::parse("08ac:0301").ok_or("model")?;
            assert_eq!(
                keys.editor_rules(scope),
                "right-alt=hangul,right-control=fn"
            );
            assert!(keys.has_fn());
            assert_eq!(keys.fn_mapping(Scope::Internal), None);
            let trigger = Pair {
                src: PAGE | 0xe4,
                dst: PAGE | signal,
            };
            assert_eq!(keys.fn_mapping(scope), Some(trigger));
            assert_eq!(
                keys.layout(Some(scope)),
                [
                    Pair {
                        src: RIGHT_ALT,
                        dst: keys.target.usage()
                    },
                    trigger
                ]
            );
            let mut loaded = Keys {
                target: keys.target,
                ..Keys::default()
            };
            loaded.merge_saved(&keys.encode())?;
            assert_eq!(keys, loaded);
        }
        Ok(())
    }

    #[test]
    fn fn_signal_reserved_only_when_configured() -> Result<(), &'static str> {
        for rule in [
            "internal,a=fn,b=fn",
            "internal,right-win=fn",
            "internal,a=fn,f20=a",
            "internal,a=fn,b=f20",
        ] {
            assert!(parse(["run", "--keyboard", rule].into_iter()).is_err());
        }
        let Ok(Command::Run { mut keys, .. }) =
            parse(["run", "--keyboard", "internal,a=f20"].into_iter())
        else {
            return Err("f20");
        };
        assert_eq!(keys.editor_rules(Scope::Internal), "right-win=hangul,a=f20");
        assert!(!keys.has_fn());
        let conflict = Profile::parse("08ac:0301,menu=fn").ok_or("fn")?;
        assert!(!conflict.valid_for(&keys));
        let replacement = Profile::parse("internal,menu=fn").ok_or("fn")?;
        assert!(replacement.valid_for(&keys));
        let before = keys.encode();
        assert!(
            keys.merge_saved("hanyeong-keyboards-v1\n08ac:0301,menu=fn\n")
                .is_err()
        );
        assert_eq!(keys.encode(), before);
        let mut saved = Keys::default();
        assert!(
            saved
                .merge_saved("hanyeong-keyboards-v1\ninternal,menu=fn\n08ac:0301,f20=b\n")
                .is_err()
        );
        assert_eq!(saved, Keys::default());
        Ok(())
    }

    #[test]
    fn physical_keys_are_unique_and_round_trip() {
        for (name, usage) in catalog() {
            assert_eq!(key_name(usage), Some(name));
            assert_eq!(catalog().filter(|(k, _)| *k == name).count(), 1);
        }
        for (code, name) in [
            (0xe0, "left-control"),
            (0xe4, "right-control"),
            (0x39, "caps-lock"),
            (0x04, "a"),
            (0x07, "d"),
            (0x29, "escape"),
            (0x52, "up"),
            (0x59, "pad-1"),
            (0x6e, "f19"),
        ] {
            assert_eq!(key_name(PAGE | code), Some(name));
        }
    }

    #[test]
    fn one_way_and_exchange_are_distinct_and_isolated() -> Result<(), &'static str> {
        let Ok(Command::Run{keys,..})=parse("run --keyboard internal,left-control=caps-lock --keyboard 08ac:0301,left-control=caps-lock,caps-lock=left-control,a=b,right-alt=hangul".split_whitespace()) else{return Err("run")};
        let mac = keys.layout(Some(Scope::Internal));
        assert_eq!(
            mac,
            [
                Pair {
                    src: RIGHT_WIN,
                    dst: PAGE | 0x6e
                },
                Pair {
                    src: PAGE | 0xe0,
                    dst: PAGE | 0x39
                }
            ]
        );
        let scope = Scope::External(Model {
            vendor: 2220,
            product: 769,
        });
        assert_eq!(
            keys.layout(Some(scope)),
            [
                Pair {
                    src: RIGHT_ALT,
                    dst: PAGE | 0x6e
                },
                Pair {
                    src: PAGE | 0xe0,
                    dst: PAGE | 0x39
                },
                Pair {
                    src: PAGE | 0x39,
                    dst: PAGE | 0xe0
                },
                Pair {
                    src: PAGE | 4,
                    dst: PAGE | 5
                }
            ]
        );
        assert_eq!(
            keys.editor_rules(scope),
            "right-alt=hangul,left-control=caps-lock,caps-lock=left-control,a=b"
        );
        Ok(())
    }

    #[test]
    fn reserved_key_and_profile_boundaries_are_checked() {
        for invalid in [
            "internal,a=f19",
            "internal,f19=b",
            "internal,a=b,a=c",
            "internal,caps-lock=hangul,b=hangul",
        ] {
            assert!(parse(["run", "--keyboard", invalid].into_iter()).is_err());
        }
        let mut arg = String::from("internal");
        for (name, _) in catalog().filter(|(name, _)| *name != "right-win").take(63) {
            arg.push_str(&format!(",{name}=a"));
        }
        assert!(parse(["run", "--keyboard", &arg].into_iter()).is_ok());
        arg.push_str(",pad-1=a");
        assert!(parse(["run", "--keyboard", &arg].into_iter()).is_err());
    }

    #[test]
    fn explicit_profile_overrides_only_one_model_and_bad_files_do_not_partially_merge()
    -> Result<(), &'static str> {
        let Ok(Command::Status(mut keys)) =
            parse(["status", "--keyboard", "internal,a=b"].into_iter())
        else {
            return Err("status");
        };
        assert!(
            keys.merge_saved("hanyeong-keyboards-v1\n08ac:0301,a=c\ninvalid\n")
                .is_err()
        );
        assert_eq!(keys.profiles.len(), 1);
        keys.merge_saved("hanyeong-keyboards-v1\ninternal,a=c\n08ac:0301,a=d\n")?;
        assert_eq!(keys.profiles.len(), 2);
        assert_eq!(keys.editor_rules(Scope::Internal), "right-win=hangul,a=b");
        Ok(())
    }
}
