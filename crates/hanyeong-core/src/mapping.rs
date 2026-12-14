//! 키보드 하나의 `UserKeyMapping` 목록을 어떻게 고칠지 정한다.
//!
//! 목록에는 다른 도구나 사용자가 넣은 매핑도 들어 있다. 한영 키와 보조 키를 한꺼번에 쓰고,
//! 걷어낼 때는 우리가 쓴 그 매핑만 걷어낸다.

/// 한 키보드에서 다루는 매핑의 상한. 넘으면 손대지 않는다.
pub const MAX_MAPPINGS: usize = 64;

/// 키 하나를 다른 키로 바꾸는 매핑. 값은 HID usage 다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pair {
    pub src: u64,
    pub dst: u64,
}

/// 한 서비스에서 실제로 바꾼 키와 이전 값. 이미 같았던 남의 매핑은 기록하지 않는다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Edit {
    pub id: u64,
    pub pair: Pair,
    pub previous: Option<u64>,
}

#[derive(PartialEq, Eq, Debug)]
pub enum Change {
    Keep,
    Write { list: Vec<Pair>, edits: Vec<Edit> },
    TooMany,
}

/// 지시한 키들을 한 번의 쓰기로 반영한다. 중복된 원본을 복원할 수 없거나 결과가 상한을 넘으면
/// 일부만 적용하지 않고 목록 전체를 그대로 둔다.
#[must_use]
pub fn apply(current: &[Pair], id: u64, wanted: &[Pair]) -> Change {
    if current.len() > MAX_MAPPINGS || wanted.len() > MAX_MAPPINGS {
        return Change::TooMany;
    }
    let mut list = current.to_vec();
    let mut edits = Vec::with_capacity(wanted.len());
    for &pair in wanted {
        if current.contains(&pair) {
            continue;
        }
        let full = list.len() == MAX_MAPPINGS;
        let mut same = list.iter_mut().filter(|old| old.src == pair.src);
        let previous = match same.next() {
            Some(old) => {
                if same.next().is_some() {
                    return Change::TooMany;
                }
                Some(core::mem::replace(old, pair).dst)
            }
            None if full => return Change::TooMany,
            None => {
                list.push(pair);
                None
            }
        };
        edits.push(Edit { id, pair, previous });
    }
    if edits.is_empty() {
        Change::Keep
    } else {
        Change::Write { list, edits }
    }
}

/// 같은 서비스에서 다시 확인할 때는 이미 보관한 원본을 유지한다.
/// 실행 도중 다른 도구가 바꾼 값이나, 불완전한 모델 정보로 달라진 설정은 덮어쓰지 않는다.
#[must_use]
pub fn recheck(current: &[Pair], id: u64, wanted: &[Pair], saved: &[Edit]) -> Change {
    if saved.iter().filter(|e| e.id == id).any(|edit| {
        !wanted.contains(&edit.pair)
            || current
                .iter()
                .any(|p| p.src == edit.pair.src && *p != edit.pair)
    }) {
        return Change::Keep;
    }
    if wanted.iter().all(|p| current.contains(p)) {
        return Change::Keep;
    }
    let mut change = apply(current, id, wanted);
    if let Change::Write { edits, .. } = &mut change {
        edits.retain(|edit| {
            !saved
                .iter()
                .any(|old| old.id == id && old.pair == edit.pair)
        });
    }
    change
}

/// 그 뒤에 다른 도구가 고친 키는 내버려 두고, 여전히 우리가 쓴 값인 키만 복원한다.
#[must_use]
pub fn remove(current: &[Pair], id: u64, edits: &[Edit]) -> Change {
    if current.len() > MAX_MAPPINGS {
        return Change::TooMany;
    }
    let mut list = current.to_vec();
    list.retain_mut(|pair| {
        let Some(edit) = edits.iter().find(|e| e.id == id && e.pair == *pair) else {
            return true;
        };
        if let Some(previous) = edit.previous {
            pair.dst = previous;
            true
        } else {
            false
        }
    });
    if list == current {
        Change::Keep
    } else {
        Change::Write {
            list,
            edits: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT_COMMAND: u64 = 0x7_0000_00E7;
    const F19: u64 = 0x7_0000_006E;
    const F18: u64 = 0x7_0000_006D;
    const CAPS: u64 = 0x7_0000_0039;
    const ESCAPE: u64 = 0x7_0000_0029;
    const WANT: Pair = Pair {
        src: RIGHT_COMMAND,
        dst: F19,
    };
    const OURS: Edit = Edit {
        id: 1,
        pair: WANT,
        previous: None,
    };
    const OTHERS: Pair = Pair {
        src: CAPS,
        dst: ESCAPE,
    };

    #[test]
    fn applying_keeps_other_mappings_and_adds_ours() {
        assert_eq!(
            apply(&[OTHERS], 1, &[WANT]),
            Change::Write {
                list: vec![OTHERS, WANT],
                edits: vec![OURS]
            }
        );
        assert_eq!(
            apply(&[], 1, &[WANT]),
            Change::Write {
                list: vec![WANT],
                edits: vec![OURS]
            }
        );
    }

    #[test]
    fn applying_twice_writes_nothing_the_second_time() {
        assert_eq!(apply(&[OTHERS, WANT], 1, &[WANT]), Change::Keep);
    }

    #[test]
    fn a_mapping_already_on_our_key_is_displaced_and_comes_back_on_removal() {
        let theirs = Pair {
            src: RIGHT_COMMAND,
            dst: F18,
        };
        let Change::Write { list, edits } = apply(&[theirs, OTHERS], 1, &[WANT]) else {
            panic!("expected a write");
        };
        assert_eq!(list, vec![WANT, OTHERS]);
        assert_eq!(
            edits,
            [Edit {
                previous: Some(F18),
                ..OURS
            }]
        );
        assert_eq!(
            remove(&list, 1, &edits),
            Change::Write {
                list: vec![theirs, OTHERS],
                edits: Vec::new()
            }
        );
    }

    #[test]
    fn removing_takes_only_our_mapping() {
        assert_eq!(
            remove(&[OTHERS, WANT], 1, &[OURS]),
            Change::Write {
                list: vec![OTHERS],
                edits: Vec::new()
            }
        );
    }

    #[test]
    fn removing_leaves_a_list_someone_changed_since() {
        let edits = [Edit {
            previous: Some(F18),
            ..OURS
        }];
        let changed = Pair {
            src: RIGHT_COMMAND,
            dst: F18,
        };
        assert_eq!(remove(&[OTHERS, changed], 1, &[OURS]), Change::Keep);
        assert_eq!(remove(&[], 1, &edits), Change::Keep);
    }

    #[test]
    fn a_list_over_the_limit_is_left_alone() {
        let many: Vec<Pair> = (0..=MAX_MAPPINGS as u64)
            .map(|index| Pair {
                src: index,
                dst: index + 1,
            })
            .collect();
        assert_eq!(apply(&many, 1, &[WANT]), Change::TooMany);
        assert_eq!(remove(&many, 1, &[OURS]), Change::TooMany);
        assert!(matches!(
            apply(&many[..MAX_MAPPINGS], 1, &[WANT]),
            Change::TooMany
        ));
    }

    #[test]
    fn rechecking_respects_later_edits_and_reconnects_with_fresh_ownership() {
        let later = Pair {
            src: RIGHT_COMMAND,
            dst: F18,
        };
        assert_eq!(recheck(&[later], 1, &[WANT], &[OURS]), Change::Keep);
        assert_eq!(
            recheck(&[], 1, &[WANT], &[OURS]),
            Change::Write {
                list: vec![WANT],
                edits: Vec::new()
            }
        );
        assert_eq!(
            recheck(&[later], 2, &[WANT], &[OURS]),
            Change::Write {
                list: vec![WANT],
                edits: vec![Edit {
                    id: 2,
                    previous: Some(F18),
                    ..OURS
                }]
            }
        );
    }

    #[test]
    fn multi_key_edits_are_atomic_and_restore_only_our_own_changes() -> Result<(), &'static str> {
        let left = Pair {
            src: 0x7_0000_00e2,
            dst: 0x7_0000_00e3,
        };
        let right = Pair {
            src: RIGHT_COMMAND,
            dst: F18,
        };
        let before = [left, right, OTHERS];
        let new = Pair {
            src: 0x7_0000_00e3,
            dst: left.src,
        };
        let Change::Write { list, edits } = apply(&before, 42, &[left, WANT, new]) else {
            return Err("expected a write");
        };
        assert_eq!(edits.len(), 2);
        assert_eq!(list, [left, WANT, OTHERS, new]);
        assert_eq!(remove(&list, 999, &edits), Change::Keep);
        let changed = Pair {
            src: new.src,
            dst: ESCAPE,
        };
        assert_eq!(
            remove(&[left, WANT, OTHERS, changed], 42, &edits),
            Change::Write {
                list: vec![left, right, OTHERS, changed],
                edits: Vec::new()
            }
        );
        assert_eq!(
            apply(&[OTHERS; MAX_MAPPINGS - 1], 42, &[left, new]),
            Change::TooMany
        );
        Ok(())
    }
}
