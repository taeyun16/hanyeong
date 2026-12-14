//! AppKit 창과 실행 중인 한영 사이의 경계. 창이 보일 때만 기기 정보를 만든다.
use std::{
    cell::RefCell,
    ffi::{CStr, c_char, c_void},
    rc::Rc,
};

use crate::{
    cf,
    ffi::{self, Ref},
    hid::Keyboards,
};
use hanyeong_core::{
    args::Keys,
    keyboard::{self, Profile, Scope},
    update,
};

pub trait Editor {
    fn keys(&self) -> &Keys;
    /// 작업 시작에 성공하면 완료 시 notify_finished를 호출한다.
    fn apply(&mut self, profile: Profile) -> update::Result<()>;
    /// 저장 결과를 메인 스레드에 반영한다. 연결된 기기가 없으면 저장만 하고 false를 돌려준다.
    fn finish(&mut self) -> Option<update::Result<bool>>;
}

thread_local! {
    static EDITOR: RefCell<Option<Rc<RefCell<dyn Editor>>>> = const {RefCell::new(None)};
}

unsafe extern "C" {
    fn hy_settings_open(
        catalog: Ref,
        models: Ref,
        default_key: Ref,
        submit: extern "C" fn(*const c_char),
        front: bool,
    );
    fn hy_settings_visible() -> bool;
    fn hy_settings_result(ok: bool, message: Ref);
    fn hy_settings_close();
}

pub fn bind(editor: Rc<RefCell<dyn Editor>>) {
    EDITOR.with(|slot| slot.replace(Some(editor)));
}

pub(crate) fn close() {
    EDITOR.with(|slot| slot.replace(None));
    // SAFETY: 메뉴바가 해제될 때 메인 스레드에서 인자 없는 함수를 부른다.
    unsafe { hy_settings_close() };
}

extern "C" fn submit(input: *const c_char) {
    let result = EDITOR.with(|slot| {
        let word = if input.is_null() {
            None
        } else {
            // SAFETY: Settings.m이 호출이 끝날 때까지 살아 있는 NSString의 UTF8String을 넘긴다.
            unsafe { CStr::from_ptr(input) }.to_str().ok()
        };
        let profile = word
            .and_then(Profile::parse)
            .ok_or("키 설정을 확인하세요.")?;
        let slot = slot.borrow();
        let editor = slot.as_ref().ok_or("한영이 종료 중입니다.")?;
        let mut editor = editor
            .try_borrow_mut()
            .map_err(|_| "기기를 확인 중입니다. 다시 시도하세요.")?;
        editor.apply(profile)
    });
    if let Err(reason) = result {
        feedback(Err(reason));
    }
}

/// 저장 스레드에서 앱이나 뷰를 참조하지 않고 메인 큐에 완료 사실만 알린다.
pub fn notify_finished() {
    // SAFETY: 프로세스 수명의 메인 큐에 정적 콜백을 등록한다. 전달할 객체는 없다.
    unsafe {
        ffi::dispatch_async_f(
            &raw const ffi::DISPATCH_MAIN_QUEUE,
            std::ptr::null_mut(),
            finished,
        )
    };
}

extern "C" fn finished(_: *mut c_void) {
    let result = EDITOR.with(|slot| {
        let slot = slot.borrow();
        let editor = slot.as_ref()?;
        let Ok(mut editor) = editor.try_borrow_mut() else {
            notify_finished();
            return None;
        };
        editor.finish()
    });
    if let Some(result) = result {
        feedback(result);
    }
}

fn feedback(result: update::Result<bool>) {
    let message = match result {
        Ok(true) => "이 키보드에 적용하고 저장했습니다.",
        Ok(false) => "저장했습니다. 이 모델을 연결하면 적용됩니다.",
        Err(reason) => reason,
    };
    let text = cf::string(message);
    let message = text.as_ref().map_or(std::ptr::null(), cf::Owned::get);
    // SAFETY: 메인 스레드에서만 호출한다. 문자열은 반환까지 유효하고 null이면 기본 안내를 쓴다.
    unsafe { hy_settings_result(result.is_ok(), message) };
}

fn models(keys: &Keys, connected: Option<&Keyboards>) -> String {
    // 연결된 모델과 저장된 모델의 합집합. 제품 이름은 표시만 하며 식별자나 규칙에 쓰지 않는다.
    let mut rows = Vec::<(Scope, String)>::new();
    if let Some(devices) = connected {
        devices.each(|keyboard| {
            let Some(scope) = keyboard.device().scope() else {
                return;
            };
            if rows.iter().any(|(known, _)| *known == scope) {
                return;
            }
            let mut name = String::new();
            keyboard.push_name(&mut name);
            name.retain(|ch| !ch.is_control());
            if name.is_empty() {
                name.push_str("키보드");
            }
            if let Some(transport) = keyboard.transport() {
                name.push_str(" · ");
                name.extend(transport.chars().filter(|ch| !ch.is_control()));
            }
            rows.push((scope, name));
        });
    }
    for p in &keys.profiles {
        if !rows.iter().any(|(known, _)| *known == p.scope) {
            rows.push((p.scope, String::new()));
        }
    }
    let mut text = String::new();
    for (scope, name) in rows {
        text.push_str(&format!("{scope}\t{name}\t{}\n", keys.editor_rules(scope)));
    }
    text
}

pub(crate) fn show(front: bool) {
    show_models(front, Keyboards::open().as_ref());
}

fn show_models(front: bool, connected: Option<&Keyboards>) {
    let info = EDITOR.with(|slot| {
        let slot = slot.borrow();
        let editor = slot.as_ref()?.try_borrow().ok()?;
        let keys = editor.keys();
        let mut names = String::new();
        for (name, usage) in keyboard::catalog() {
            if usage != keys.target.usage() {
                names.push_str(name);
                names.push(' ');
            }
        }
        Some((
            cf::string(names.trim_end())?,
            cf::string(&models(keys, connected))?,
            cf::string(keyboard::key_name(keys.source.usage())?)?,
        ))
    });
    if let Some((names, devices, source)) = info {
        // SAFETY: AppKit 메뉴와 주기적 확인은 모두 메인 스레드다. 세 CFString은 호출 동안 유효하고
        // 창은 문자열을 복사한다. submit은 프로세스 수명의 함수다.
        unsafe { hy_settings_open(names.get(), devices.get(), source.get(), submit, front) };
    }
}

pub fn refresh(connected: &Keyboards) {
    // SAFETY: 메인 런 루프의 기기 확인 직후 호출한다.
    if unsafe { hy_settings_visible() } {
        show_models(false, Some(connected));
    }
}
