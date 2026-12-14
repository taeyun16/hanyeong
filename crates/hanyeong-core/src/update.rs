//! 사용자가 명시적으로 고친 레이아웃의 적용과 실패 복구. 주기적인 재확인과 구분한다.
use crate::mapping::{self, Change, Edit, MAX_MAPPINGS, Pair};

pub struct Update {
    id: u64,
    before: Vec<Pair>,
    after: Vec<Pair>,
    edits: Vec<Edit>,
}

pub type Result<T> = core::result::Result<T, &'static str>;

/// 원래의 매핑 위에 새 설정을 한 번만 합성한다. 따라서 A→B→C로 편집해도 종료 시 A로 돌아간다.
pub fn plan(id: u64, before: Vec<Pair>, saved: &[Edit], wanted: &[Pair]) -> Result<Update> {
    if before.len() > MAX_MAPPINGS {
        return Err("키보드의 매핑이 너무 많습니다.");
    }
    for old in saved.iter().filter(|edit| edit.id == id) {
        if !before.contains(&old.pair)
            || before
                .iter()
                .any(|p| p.src == old.pair.src && *p != old.pair)
        {
            return Err("다른 도구가 변경한 키가 있습니다. 현재 매핑을 확인하세요.");
        }
    }
    let original = match mapping::remove(&before, id, saved) {
        Change::Write { list, .. } => list,
        Change::Keep => before.to_vec(),
        Change::TooMany => return Err("기존 키 매핑을 복원할 수 없습니다."),
    };
    let (after, edits) = match mapping::apply(&original, id, wanted) {
        Change::Write { list, edits } => (list, edits),
        Change::Keep => (original, Vec::new()),
        Change::TooMany => return Err("기존 매핑과 합쳐 64개를 넘거나 원본 키가 중복됩니다."),
    };
    Ok(Update {
        id,
        before,
        after,
        edits,
    })
}

/// replace는 원본을 다시 확인하고, 쓰기 뒤 읽어서 검증한다. 실패 복구도 같은 검증을 거친다.
pub fn commit(
    changes: &[Update],
    saved: &mut Vec<Edit>,
    mut journal: impl FnMut(&[Edit]) -> bool,
    mut replace: impl FnMut(u64, &[Pair], &[Pair]) -> bool,
    persist: impl FnOnce() -> bool,
) -> Result<()> {
    if changes.is_empty() {
        return persist()
            .then_some(())
            .ok_or("키보드 설정을 저장하지 못했습니다.");
    }
    // 전환 중 종료돼도 이전 값과 새 값 둘 중 실제로 남아 있는 항목만 복구한다.
    let mut pending = saved.to_vec();
    let mut next: Vec<_> = saved
        .iter()
        .filter(|old| !changes.iter().any(|c| c.id == old.id))
        .copied()
        .collect();
    for c in changes {
        next.extend_from_slice(&c.edits);
        pending.extend_from_slice(&c.edits);
    }
    if !journal(&pending) {
        return Err("복원 기록을 저장하지 못했습니다.");
    }
    let mut attempted = 0_usize;
    let mut success = true;
    for c in changes {
        attempted = attempted.saturating_add(1);
        if c.before != c.after && !replace(c.id, &c.before, &c.after) {
            success = false;
            break;
        }
    }
    if success && persist() {
        *saved = next;
        // 정리 실패 시에도 이미 저장한 pending으로 강제 종료 뒤 복구할 수 있다.
        let _ = journal(saved);
        return Ok(());
    }
    let mut rollback = true;
    for c in changes.iter().take(attempted).rev() {
        if c.before != c.after && !replace(c.id, &c.after, &c.before) {
            rollback = false;
        }
    }
    if !rollback {
        *saved = pending;
        return Err(
            "일부 기기를 되돌리지 못했습니다. 연결을 확인한 뒤 한영을 종료하고 다시 켜세요.",
        );
    }
    let _ = journal(saved);
    Err(if success {
        "설정 저장 실패로 변경을 취소했습니다."
    } else {
        "기기 확인 실패로 변경을 취소했습니다."
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const CTRL: u64 = 0x7_0000_00e0;
    const CAPS: Pair = Pair {
        src: CTRL,
        dst: 0x7_0000_0039,
    };
    const ALT: Pair = Pair {
        src: CTRL,
        dst: 0x7_0000_00e2,
    };
    const ESC: Pair = Pair {
        src: CTRL,
        dst: 0x7_0000_0029,
    };
    const OLD: Edit = Edit {
        id: 1,
        pair: CAPS,
        previous: Some(ESC.dst),
    };
    #[test]
    fn editing_twice_restores_the_real_original() -> Result<()> {
        let change = plan(1, vec![CAPS], &[OLD], &[ALT])?;
        assert_eq!(change.after, [ALT]);
        assert_eq!(change.edits, [Edit { pair: ALT, ..OLD }]);
        let reset = plan(1, change.after, &change.edits, &[])?;
        assert_eq!(reset.after, [ESC]);
        assert!(reset.edits.is_empty());
        assert!(plan(1, vec![ESC], &[OLD], &[ALT]).is_err());
        Ok(())
    }
    #[test]
    fn failed_second_service_or_persistence_reverts_the_first() -> Result<()> {
        for fail_device in [true, false] {
            let mut saved = vec![OLD];
            let changes = [
                plan(1, vec![CAPS], &saved, &[ALT])?,
                plan(2, vec![], &saved, &[ALT])?,
            ];
            let mut first = vec![CAPS];
            let mut second = Vec::new();
            let mut kept = Vec::new();
            let result = commit(
                &changes,
                &mut saved,
                |records| {
                    kept = records.to_vec();
                    true
                },
                |id, expected, list| {
                    let current = if id == 1 { &mut first } else { &mut second };
                    if current == list {
                        return true;
                    }
                    if current != expected || (fail_device && id == 2) {
                        return false;
                    }
                    *current = list.to_vec();
                    true
                },
                || false,
            );
            assert!(result.is_err());
            assert_eq!(first, [CAPS]);
            assert!(second.is_empty());
            assert_eq!(saved, [OLD]);
            assert_eq!(kept, saved);
        }
        Ok(())
    }
}
