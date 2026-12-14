//! 입력 소스 조회는 메인 런 루프에서만 한다. 실시간 탭은 조회 결과 한 비트만 읽는다.
use crate::cf::{self, Owned};
use crate::ffi::{self, Ref};
use crate::tray;
use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicBool, Ordering};
use hanyeong_core::language::{Language, Source};
use std::sync::Arc;

const MODE: &str = "dev.hanyeong.inputmethod.Lab.mode";
const QUERY: &str = "dev.hanyeong.inputmethod.Lab.query";

fn selected() -> Source {
    // SAFETY: 메인 스레드에서 호출한다. Copy로 얻은 입력 소스를 속성 검사까지 보유한다.
    let Some(source) = (unsafe { Owned::adopt(ffi::TISCopyCurrentKeyboardInputSource()) }) else {
        return Source::System(Language::Unknown);
    };
    // SAFETY: 둘 다 Carbon의 CFString 속성 키다. 반환된 값은 source가 소유한다.
    let (id, bundle) = unsafe {
        (
            ffi::TISGetInputSourceProperty(source.get(), ffi::kTISPropertyInputSourceID),
            ffi::TISGetInputSourceProperty(source.get(), ffi::kTISPropertyBundleID),
        )
    };
    let mut key = String::new();
    let mut owner = String::new();
    cf::push_string(id, &mut key);
    cf::push_string(bundle, &mut owner);
    Source::identify(&key, &owner)
}

fn refresh(active: &AtomicBool) {
    let source = selected();
    let was_lab = active.swap(source == Source::Lab, Ordering::Relaxed);
    if !was_lab || source != Source::Lab {
        tray::show_language(source.display(""));
    }
    // 시작·입력 소스 전환·기존 주기 검사에서 유실된 알림을 보완한다.
    if source == Source::Lab
        && let Some(query) = cf::string(QUERY)
    {
        // SAFETY: 메인 런 루프에서 유효한 이름만 보내며 객체와 사용자 데이터는 없다.
        unsafe {
            ffi::CFNotificationCenterPostNotification(
                ffi::CFNotificationCenterGetDistributedCenter(),
                query.get(),
                ptr::null(),
                ptr::null(),
                1,
            );
        }
    }
}

extern "C" fn mode_changed(_: Ref, _: *mut c_void, _: Ref, object: *const c_void, _: Ref) {
    // 모드 알림은 표시 전용이다. 탭의 키 처리 경로는 TIS만 결정한다.
    let mut mode = String::new();
    if cf::push_string(object, &mut mode) && matches!(mode.as_str(), "ko" | "en" | "idle") {
        tray::show_language(selected().display(&mode));
    }
}

extern "C" fn changed(_: Ref, observer: *mut c_void, _: Ref, _: *const c_void, _: Ref) {
    // SAFETY: 등록을 해제할 때까지 Watch가 보유한 Arc다. 메인 런 루프에서만 콜백을 실행한다.
    if let Some(active) = unsafe { observer.cast::<AtomicBool>().as_ref() } {
        refresh(active);
    }
}

pub struct Watch {
    center: Ref,
    active: Arc<AtomicBool>,
}

impl Watch {
    pub(crate) fn start(active: Arc<AtomicBool>) -> Self {
        let mode = cf::string(MODE);
        // SAFETY: 분산 알림 센터와 알림 이름은 프로세스 수명 동안 유효하다.
        // Arc의 주소는 고정되고 Drop에서 등록을 먼저 해제한다.
        let center = unsafe {
            let center = ffi::CFNotificationCenterGetDistributedCenter();
            ffi::CFNotificationCenterAddObserver(
                center,
                Arc::as_ptr(&active).cast(),
                changed,
                ffi::kTISNotifySelectedKeyboardInputSourceChanged,
                ptr::null(),
                ffi::DELIVER_IMMEDIATELY,
            );
            if let Some(mode) = mode {
                ffi::CFNotificationCenterAddObserver(
                    center,
                    Arc::as_ptr(&active).cast(),
                    mode_changed,
                    mode.get(),
                    ptr::null(),
                    ffi::DELIVER_IMMEDIATELY,
                );
            }
            center
        };
        let watch = Self { center, active };
        watch.refresh();
        watch
    }

    pub fn refresh(&self) {
        refresh(&self.active);
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        // SAFETY: 등록한 주소 그대로, 메인 스레드에서 마지막 참조를 놓기 전에 해제한다.
        unsafe {
            ffi::CFNotificationCenterRemoveEveryObserver(
                self.center,
                Arc::as_ptr(&self.active).cast(),
            );
        }
        self.active.store(false, Ordering::Relaxed);
    }
}
