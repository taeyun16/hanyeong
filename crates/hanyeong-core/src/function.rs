//! 숫자열 Fn. 누르기 시작할 때 결정한 키로 반복과 뗌도 보낸다.
use crate::press::Kind;

#[derive(Debug, PartialEq, Eq)]
pub struct FunctionKey {
    pub code: i64,
    pub character: u16,
}

/// Carbon Events.h의 kVK_ANSI_* → kVK_F*, AppKit의 NSF1FunctionKey부터 차례로.
fn function(code: i64) -> Option<(u16, FunctionKey)> {
    let (index, code) = match code {
        18 => (0, 122),
        19 => (1, 120),
        20 => (2, 99),
        21 => (3, 118),
        23 => (4, 96),
        22 => (5, 97),
        26 => (6, 98),
        28 => (7, 100),
        25 => (8, 101),
        29 => (9, 109),
        27 => (10, 103),
        24 => (11, 111),
        _ => return None,
    };
    Some((
        1 << index,
        FunctionKey {
            code,
            character: 0xf704_u16.saturating_add(index),
        },
    ))
}

#[derive(Default)]
pub struct Layer {
    held: bool,
    /// 동시에 눌린 숫자 중 F키로 전달한 위치만 기억한다.
    down: u16,
}

impl Layer {
    pub fn trigger(&mut self, kind: Kind, repeat: bool) {
        if kind == Kind::Up || !repeat {
            self.held = kind == Kind::Down;
        }
    }

    #[must_use]
    pub fn interested(&self, code: i64) -> bool {
        (self.held || self.down != 0) && matches!(code, 18..=29)
    }

    pub fn number(&mut self, code: i64, kind: Kind, repeat: bool) -> Option<FunctionKey> {
        let (bit, key) = function(code)?;
        if kind == Kind::Down && !repeat {
            if self.held {
                self.down |= bit;
            } else {
                self.down &= !bit;
            }
        }
        if self.down & bit == 0 {
            return None;
        }
        if kind == Kind::Up {
            self.down &= !bit;
        }
        Some(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Kind::{Down, Up};

    #[test]
    fn top_row_only_while_held() {
        let mut layer = Layer::default();
        let row = [18, 19, 20, 21, 23, 22, 26, 28, 25, 29, 27, 24];
        let output = [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111];
        for ((code, expected), character) in row.into_iter().zip(output).zip(0xf704..=0xf70f) {
            assert!(!layer.interested(code));
            assert_eq!(layer.number(code, Down, false), None);
            assert_eq!(layer.number(code, Up, false), None);
            layer.trigger(Down, false);
            assert!(layer.interested(code));
            for kind in [Down, Up] {
                assert_eq!(
                    layer.number(code, kind, false),
                    Some(FunctionKey {
                        code: expected,
                        character
                    })
                );
            }
            layer.trigger(Up, false);
        }
        layer.trigger(Down, false);
        for code in [0, 17, 30, 50, 82, 83, 122] {
            assert!(!layer.interested(code));
            assert_eq!(layer.number(code, Down, false), None);
        }
    }

    #[test]
    fn repeats_and_releases_follow_the_first_down() {
        let mut l = Layer::default();
        assert_eq!(l.number(18, Down, false), None);
        l.trigger(Down, false);
        assert_eq!(l.number(18, Down, true), None);
        assert_eq!(l.number(18, Up, false), None);
        let f2 = l.number(19, Down, false);
        let f3 = l.number(20, Down, false);
        assert!(f2.is_some() && f3.is_some());
        l.trigger(Up, false);
        l.trigger(Down, true);
        assert_eq!(l.number(18, Down, false), None);
        assert_eq!(l.number(19, Down, true), f2);
        assert_eq!(l.number(20, Up, false), f3);
        assert_eq!(l.number(19, Up, false), f2);
        assert!(!l.interested(19));
        assert_eq!(l.number(19, Down, false), None);
    }
}
