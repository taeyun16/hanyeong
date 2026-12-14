//! 강제 종료 뒤에도 자신이 실제로 바꾼 매핑만 되돌리도록 HID 쓰기 전에 기록한다.

use core::ptr;

use hanyeong_core::install::LABEL;
use hanyeong_core::mapping::{Edit, Pair};

use crate::cf::{self, Owned};
use crate::ffi;
use crate::hid::MAX_KEYBOARDS;

const RECORD: &str = "keyboard.edits";
/// 프로필 변경 도중에는 이전 기록과 다음 기록을 모두 보관한다.
pub const LIMIT: usize = MAX_KEYBOARDS * hanyeong_core::mapping::MAX_MAPPINGS * 2;

fn encode(edits: &[Edit]) -> Option<Owned> {
    if edits.len() > LIMIT {
        return None;
    }
    let mut lines = Vec::with_capacity(edits.len());
    for edit in edits {
        let Pair { src, dst } = edit.pair;
        let mut line = format!("{} {src} {dst}", edit.id);
        if let Some(previous) = edit.previous {
            line.push_str(&format!(" {previous}"));
        }
        lines.push(cf::string(&line)?);
    }
    let items: Vec<_> = lines.iter().map(Owned::get).collect();
    cf::array(&items)
}

fn decode(value: &Owned) -> Option<Vec<Edit>> {
    let count = cf::count(value.get());
    if !cf::is_array(value.get()) || count > LIMIT {
        return None;
    }
    let mut edits = Vec::with_capacity(count);
    cf::each(value.get(), LIMIT, |line| {
        let mut text = String::new();
        cf::push_string(line, &mut text);
        let mut fields = text.split_whitespace().map(str::parse::<u64>);
        let (Some(Ok(id)), Some(Ok(src)), Some(Ok(dst))) =
            (fields.next(), fields.next(), fields.next())
        else {
            return;
        };
        if let Ok(previous) = fields.next().transpose()
            && fields.next().is_none()
        {
            edits.push(Edit {
                id,
                pair: Pair { src, dst },
                previous,
            });
        }
    });
    (edits.len() == count).then_some(edits)
}

#[must_use]
pub fn load() -> Option<Vec<Edit>> {
    let key = cf::string(RECORD)?;
    let domain = cf::string(LABEL)?;
    // SAFETY: 키와 도메인은 살아 있는 CFString 이고 Copy 반환값은 우리가 소유한다.
    let value = unsafe { Owned::adopt(ffi::CFPreferencesCopyAppValue(key.get(), domain.get())) };
    value.as_ref().map_or_else(|| Some(Vec::new()), decode)
}

#[must_use]
pub fn save(edits: &[Edit]) -> bool {
    let (Some(key), Some(domain), Some(value)) =
        (cf::string(RECORD), cf::string(LABEL), encode(edits))
    else {
        return false;
    };
    let data = if edits.is_empty() {
        ptr::null()
    } else {
        value.get()
    };
    // SAFETY: 문자열과 배열은 동기화까지 살아 있다. null 이면 기록을 지운다.
    unsafe {
        ffi::CFPreferencesSetAppValue(key.get(), data, domain.get());
        ffi::CFPreferencesAppSynchronize(domain.get()) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_round_trip_including_absent_and_zero_values() {
        let edits = [None, Some(0), Some(u64::MAX)].map(|previous| Edit {
            id: u64::MAX,
            pair: Pair {
                src: 0x7_0000_00e6,
                dst: 0x7_0000_006e,
            },
            previous,
        });
        assert_eq!(
            encode(&edits).as_ref().and_then(decode).as_deref(),
            Some(edits.as_slice())
        );
    }
}
