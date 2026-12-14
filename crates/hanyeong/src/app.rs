//! `run` 과 `restore`: 키 매핑과 단축키를 걸고, 탭을 붙이고, 끝날 때 되돌린다.

use hanyeong_core::{
    keyboard::{MAX_PROFILES, Profile, Scope},
    update,
};
use hanyeong_mac::settings::{self, Editor};
use std::{cell::RefCell, rc::Rc, time::Duration};

use hanyeong_core::args::Keys;
use hanyeong_core::lag::{self, Diagnostics, Lag};
use hanyeong_core::mapping::{self, Change, Edit};
use hanyeong_core::recheck::{IDLE_MS, Recheck};
use hanyeong_core::secure::{Notice, SecureWatch};
use hanyeong_mac::hid::{Keyboard, Keyboards, MAX_KEYBOARDS};
use hanyeong_mac::hid_saved;
use hanyeong_mac::hotkey::{self, Released};
use hanyeong_mac::secure;
use hanyeong_mac::session::{self, Events};
use hanyeong_mac::tap::{LayerControl, Tap};
use hanyeong_mac::tray::Tray;
use hanyeong_mac::trust;

use crate::rivals::{rival, running};

struct Save {
    keys: Keys,
    edits: Vec<Edit>,
}

struct Applied {
    attached: bool,
    layer_active: bool,
}

struct Completed {
    save: Save,
    result: update::Result<Applied>,
}

struct App {
    pending: Option<std::thread::JoinHandle<Completed>>,
    keys: Keys,
    layer: Option<LayerControl>,
    recheck: Recheck,
    edits: Vec<Edit>,
    /// 쓰기를 거부한 키보드. 같은 말을 되풀이하지 않으려고 기억한다.
    refused: Vec<u64>,
}

/// Fn 규칙이 있을 때만 해당 서비스에서 실제 매핑을 다시 확인한다.
fn layer_active(keys: &Keys, devices: &Keyboards) -> bool {
    keys.has_fn()
        && devices.any(|keyboard| {
            keyboard
                .device()
                .scope()
                .and_then(|scope| keys.fn_mapping(scope))
                .is_some_and(|pair| keyboard.mappings().is_some_and(|list| list.contains(&pair)))
        })
}

impl App {
    fn note(list: &mut Vec<u64>, id: u64) -> bool {
        if list.contains(&id) || list.len() >= MAX_KEYBOARDS {
            return false;
        }
        list.push(id);
        true
    }

    fn apply_to(&mut self, keyboard: &Keyboard<'_>) {
        let Some(id) = keyboard.id() else {
            return;
        };
        let Some(current) = keyboard.mappings() else {
            if Self::note(&mut self.refused, id) {
                err!("hanyeong: 키보드 {id:#x} 의 키 매핑을 읽을 수 없어 건너뜁니다");
            }
            return;
        };
        let wanted = self.keys.mappings(keyboard.device());
        match mapping::recheck(&current, id, &wanted, &self.edits) {
            Change::Keep => {}
            Change::TooMany => {
                if Self::note(&mut self.refused, id) {
                    err!("hanyeong: 키보드 {id:#x} 의 키 매핑이 너무 많아 건너뜁니다");
                }
            }
            Change::Write { list, edits } => {
                let last = self.edits.len();
                self.edits.extend(edits);
                if self.edits.len() != last && !hid_saved::save(&self.edits) {
                    self.edits.truncate(last);
                    err!("hanyeong: 키보드 {id:#x} 의 원래 키 매핑을 저장하지 못했습니다");
                    return;
                }
                if !keyboard.set_mappings(&list) {
                    self.edits.truncate(last);
                    if !hid_saved::save(&self.edits) {
                        err!("hanyeong: 키 매핑 복원 기록을 갱신하지 못했습니다");
                    }
                    if Self::note(&mut self.refused, id) {
                        err!("hanyeong: 키보드 {id:#x} 가 키 매핑을 받지 않습니다");
                    }
                    return;
                }
                let mut name = String::new();
                keyboard.push_name(&mut name);
                out!("hanyeong: 한영 키를 걸었습니다: {name} ({id:#x})");
            }
        }
    }

    /// 창이 열려 있으면 이 회차의 서비스와 기기 정보를 그대로 넘긴다.
    fn apply_all(&mut self) -> Option<Keyboards> {
        let Some(keyboards) = Keyboards::open() else {
            err!("hanyeong: 키보드 목록을 읽지 못했습니다");
            return None;
        };
        let mut attached = Vec::with_capacity(MAX_KEYBOARDS);
        keyboards.each(|keyboard| {
            if let Some(id) = keyboard.id() {
                attached.push(id);
            }
        });
        // 서비스 목록을 일시적으로 비워 주는 경우에는 복원 기록을 잃지 않는다.
        if !attached.is_empty() {
            self.edits.retain(|e| attached.contains(&e.id));
            self.refused.retain(|id| attached.contains(id));
            keyboards.each(|keyboard| self.apply_to(keyboard));
        }
        if let Some(layer) = &self.layer {
            layer.set_enabled(layer_active(&self.keys, &keyboards));
        }
        Some(keyboards)
    }

    /// 정상 종료와 비정상 종료 후 복구가 같은 기록을 쓴다.
    fn remove_all(&self) -> bool {
        if self.edits.is_empty() {
            return hid_saved::save(&[]);
        }
        let Some(keyboards) = Keyboards::open() else {
            err!("hanyeong: 키보드 목록을 읽지 못해 키 매핑을 되돌리지 못했습니다");
            return false;
        };
        let mut removed = 0_usize;
        let mut ok = true;
        keyboards.each(|keyboard| {
            let Some(id) = keyboard.id() else { return };
            if !self.edits.iter().any(|edit| edit.id == id) {
                return;
            }
            let Some(current) = keyboard.mappings() else {
                err!("hanyeong: 키보드 {id:#x} 의 키 매핑을 읽을 수 없어 복원 기록을 남깁니다");
                ok = false;
                return;
            };
            match mapping::remove(&current, id, &self.edits) {
                Change::Keep => {}
                Change::Write { list, .. } if keyboard.set_mappings(&list) => {
                    removed = removed.saturating_add(1);
                }
                _ => {
                    err!("hanyeong: 키보드 {id:#x} 의 키 매핑을 되돌리지 못했습니다");
                    ok = false;
                }
            }
        });
        out!("hanyeong: 키보드 {removed} 대의 키 매핑을 되돌렸습니다");
        ok && hid_saved::save(&[])
    }
}

impl Editor for App {
    fn keys(&self) -> &Keys {
        &self.keys
    }

    fn apply(&mut self, profile: Profile) -> update::Result<()> {
        self.start_save(profile, Save::commit_layout, settings::notify_finished)
    }

    fn finish(&mut self) -> Option<update::Result<bool>> {
        // 완료 통지를 받았을 때와 종료 시에만 합류한다. 스레드는 AppKit에 접근하지 않는다.
        let work = self.pending.take()?;
        Some(match work.join() {
            Ok(done) => self.accept(done),
            Err(_) => Err("저장 작업이 중단됐습니다."),
        })
    }
}

impl App {
    fn start_save(
        &mut self,
        profile: Profile,
        commit: fn(&mut Save, Scope) -> update::Result<Applied>,
        notify: fn(),
    ) -> update::Result<()> {
        if self.pending.is_some() {
            return Err("이미 저장 중입니다.");
        }
        if profile.fn_conflict(&self.keys) {
            return Err(
                if self.keys.target.fn_signal() == hanyeong_core::keys::TargetKey::F20 {
                    "숫자열 Fn을 쓰려면 모든 모델에서 F20 매핑을 해제하세요."
                } else {
                    "숫자열 Fn을 쓰려면 모든 모델에서 F19 매핑을 해제하세요."
                },
            );
        }
        if !profile.valid_for(&self.keys) {
            return Err("한영 키 또는 대상 F 키가 충돌합니다.");
        }
        let scope = profile.scope;
        let reset = profile.is_default(&self.keys);
        // 한 번에 한 모델만 적용한다. 성공 전까지 메인 스레드는 마지막 확정값을 유지한다.
        let mut profiles = self.keys.profiles.to_vec();
        profiles.retain(|p| p.scope != scope);
        if !reset {
            if profiles.len() >= MAX_PROFILES {
                return Err("모델을 64개까지 저장할 수 있습니다.");
            }
            profiles.push(profile);
        }
        let mut save = Save {
            keys: Keys {
                profiles,
                source: self.keys.source,
                target: self.keys.target,
            },
            edits: self.edits.to_vec(),
        };
        self.pending = Some(
            std::thread::Builder::new()
                .name("hanyeong-save".into())
                .spawn(move || {
                    let result = commit(&mut save, scope);
                    notify();
                    Completed { save, result }
                })
                .map_err(|_| "저장 작업을 시작하지 못했습니다.")?,
        );
        Ok(())
    }

    fn accept(&mut self, done: Completed) -> update::Result<bool> {
        // 쓰기 도중 복구까지 실패했다면 새 복원 기록으로 종료 시 다시 시도한다.
        self.edits = done.save.edits;
        let applied = done.result?;
        self.keys = done.save.keys;
        if let Some(layer) = &self.layer {
            layer.release();
            layer.set_enabled(applied.layer_active);
        }
        Ok(applied.attached)
    }
}

impl Save {
    /// 서비스 목록과 HID 참조는 이 작업 스레드 안에서만 사용한다.
    fn commit_layout(&mut self, scope: Scope) -> update::Result<Applied> {
        let devices = Keyboards::open().ok_or("키보드 목록을 읽지 못했습니다.")?;
        let wanted = self.keys.layout(Some(scope));
        let mut changes = Vec::with_capacity(MAX_KEYBOARDS);
        let mut check = Ok(());
        devices.each(|keyboard| {
            if check.is_err() || keyboard.device().scope() != Some(scope) {
                return;
            }
            let (Some(id), Some(current)) = (keyboard.id(), keyboard.mappings()) else {
                check = Err("기존 키 매핑을 읽지 못했습니다.");
                return;
            };
            match update::plan(id, current, &self.edits, &wanted) {
                Ok(plan) => changes.push(plan),
                Err(e) => check = Err(e),
            }
        });
        check?;
        update::commit(
            &changes,
            &mut self.edits,
            hid_saved::save,
            |id, expected, desired| {
                devices.any(|keyboard| {
                    keyboard.id() == Some(id)
                        && keyboard.mappings().is_some_and(|list| {
                            list == desired
                                || (list == expected
                                    && keyboard.set_mappings(desired)
                                    && keyboard.mappings().as_deref() == Some(desired))
                        })
                })
            },
            || crate::layouts::save(&self.keys).is_ok(),
        )?;
        Ok(Applied {
            attached: !changes.is_empty(),
            layer_active: layer_active(&self.keys, &devices),
        })
    }
}

/// 보안 입력을 켠 프로세스를 `이름(번호)` 로 적는다.
pub fn owner(pid: i64) -> String {
    let mut text = String::new();
    if pid <= 0 {
        text.push_str("알 수 없는 프로세스");
    } else if secure::push_process_name(pid, &mut text) {
        text.push_str(&format!("({pid})"));
    } else {
        text.push_str(&format!("프로세스 {pid}"));
    }
    text
}

/// 탭이 붙어 도는 동안의 앱. 확인할 때마다 탭이 모은 대기 분포를 가져와, 늦은 누름이 있었으면 남긴다.
struct Running<'a> {
    source: hanyeong_mac::tap::InputSourceWatch,
    app: &'a RefCell<App>,
    tap: &'a Tap,
    lag: Lag,
    secure: SecureWatch,
}

impl Running<'_> {
    /// 보안 입력이 켜지거나 풀렸으면 남긴다. 켜진 동안에는 한영 키가 탭에 오지 않는다.
    fn check_secure(&mut self) {
        let notice = self.secure.observe(secure::state());
        if notice.is_some() {
            self.tap.layer_control().release();
        }
        match notice {
            Some(Notice::On { pid }) => err!(
                "hanyeong: 보안 입력이 켜져 있습니다: {}. 그동안 한영 키는 hanyeong 에 닿지 않아 뗄 때 \
                 시스템이 전환하고, 기기가 바쁘면 누름을 잃습니다. 그 앱의 암호 입력란을 벗어나거나 앱을 \
                 다시 띄우면 풀립니다",
                owner(pid)
            ),
            Some(Notice::Off) => out!("hanyeong: 보안 입력이 풀렸습니다"),
            None => {}
        }
    }

    fn collect(&mut self) {
        report_diagnostics(&self.tap.take_diagnostics());
        let recent = self.tap.take_lag();
        if recent.slow() > 0 {
            out!(
                "hanyeong: 지난 확인 뒤로 한영 키가 늦게 닿았습니다: {} ms 이상 {}번, 가장 늦은 것 {:.1} ms",
                lag::SLOW_MS,
                recent.slow(),
                ms(recent.max_ns)
            );
        }
        self.lag.add(&recent);
    }
}

impl Events for Running<'_> {
    fn recheck(&mut self) -> u32 {
        self.source.refresh();
        self.collect();
        self.check_secure();
        let (keyboards, delay) = if let Ok(mut app) = self.app.try_borrow_mut() {
            if app.pending.is_some() {
                // 같은 기기의 매핑과 복원 기록에 두 작업이 동시에 쓰지 않게 한다.
                return hanyeong_core::recheck::FIRST_MS;
            }
            (app.apply_all(), app.recheck.checked())
        } else {
            return hanyeong_core::recheck::FIRST_MS;
        };
        if let Some(keyboards) = keyboards {
            settings::refresh(&keyboards);
        }
        delay
    }

    fn device_changed(&mut self) -> u32 {
        self.tap.layer_control().release();
        self.app
            .try_borrow_mut()
            .map_or(hanyeong_core::recheck::FIRST_MS, |mut app| {
                app.recheck.device_changed()
            })
    }
}

/// 로그에 보이는 ms 값. 2^53 ns(약 104일)까지는 정확하다.
fn ms(ns: u64) -> f64 {
    ns as f64 / 1_000_000.0
}

/// 키 값이나 원본 시각 없이 표본 수와 소요 시간만 남긴다.
fn report_diagnostics(stats: &Diagnostics) {
    for (name, samples) in [
        ("일반 키 도착 대기", &stats.ordinary),
        ("한영 이벤트 생성·전송", &stats.pulse),
    ] {
        let Some(mean) = samples.mean_ns() else {
            if samples.unknown > 0 {
                out!(
                    "hanyeong: 입력 지연 진단 · {name} · 측정 불가 {}개",
                    samples.unknown
                );
            }
            continue;
        };
        out!(
            "hanyeong: 입력 지연 진단 · {name} · 표본 {}개, 평균 {:.3} ms, 최대 {:.3} ms, {} ms 이상 {}개, 측정 불가 {}개 ({})",
            samples.measured(),
            ms(mean),
            ms(samples.max_ns),
            lag::SLOW_MS,
            samples.slow(),
            samples.unknown,
            lag_spread(samples)
        );
    }
}

fn lag_spread(total: &Lag) -> String {
    let mut spread = String::new();
    let mut lower = 0_u64;
    for (index, count) in total.counts.iter().enumerate() {
        if !spread.is_empty() {
            spread.push_str(" · ");
        }
        match lag::BOUNDS_MS.get(index) {
            Some(upper) => {
                spread.push_str(&format!("{lower}~{upper} ms {count}"));
                lower = *upper;
            }
            None => spread.push_str(&format!("{lower} ms~ {count}")),
        }
    }
    spread
}

/// 실행 전체의 대기 분포를 한 줄로 남긴다.
fn report_lag(total: &Lag) {
    let spread = lag_spread(total);
    out!(
        "hanyeong: 한영 키가 hanyeong 에 닿기까지: {}번, {} ms 이상 {}번, 가장 늦은 것 {:.1} ms, 잴 수 없음 {}번 ({spread})",
        total.measured(),
        lag::SLOW_MS,
        total.slow(),
        ms(total.max_ns),
        total.unknown
    );
}

fn new_app(keys: Keys) -> Option<App> {
    let Some(edits) = hid_saved::load() else {
        err!("hanyeong: 키 매핑 복원 기록을 읽지 못했습니다");
        return None;
    };
    Some(App {
        pending: None,
        keys,
        layer: None,
        edits,
        recheck: Recheck::new(),
        refused: Vec::new(),
    })
}

/// 걸어 둔 것을 되돌린다. 전부 되돌렸으면 참.
fn undo(app: &App) -> bool {
    let restored = app.remove_all();
    match hotkey::release() {
        Ok(Released::Restored) => out!("hanyeong: 입력 소스 단축키를 원래대로 되돌렸습니다"),
        Ok(Released::Forgotten) => {
            out!("hanyeong: 입력 소스 단축키는 그 뒤에 바뀌어 있어 그대로 둡니다");
        }
        Ok(Released::Untouched) => {}
        Err(error) => {
            err!("hanyeong: {error}");
            return false;
        }
    }
    restored
}

/// 권한이 없을 때 끝내기 전에 쉬는 시간. 로그인 항목은 실패로 끝나면 다시 띄워지므로, 이만큼의
/// 간격으로 새 프로세스가 권한을 다시 확인하게 된다.
const TRUST_RETRY: Duration = Duration::from_secs(5);

/// 접근성 권한이 있는지 본다. 없으면 한 번만 설정 화면을 열어 안내하고 거짓을 돌려준다.
///
/// 프로세스 안에서 기다리지 않는다: 2026-11-16 에 설치본이 10분 동안 기다리기만 하고 권한을 받지
/// 못했다(안내 창이 뜨지 않았거나, 켠 것을 돌고 있던 프로세스가 알아채지 못했다). 새로 뜬
/// 프로세스의 판단은 확실하다.
fn check_trust() -> bool {
    if trust::trusted() {
        if trust::prompted() {
            trust::set_prompted(false);
        }
        return true;
    }
    if !trust::prompted() {
        trust::request();
        trust::open_settings();
        trust::set_prompted(true);
        err!(
            "hanyeong: 접근성 권한이 없습니다. 시스템 설정 → 개인정보 보호 및 보안 → 기기 제어 및 데이터 접근 \
             (일부 버전은 손쉬운 사용)에서 hanyeong을 켜 주세요. 목록에 없으면 + 로 /Applications/hanyeong.app을 \
             추가하세요. 터미널에서 직접 run을 실행했다면 해당 터미널의 권한을 확인하세요."
        );
    }
    std::thread::sleep(TRUST_RETRY);
    false
}

pub fn run(mut keys: Keys, diagnostics: bool) -> bool {
    // 권한부터 본다. 로그인 항목이 권한을 기다리는 동안 터미널에서 띄운 것이 돌고 있어도 안내는
    // 나가야 한다.
    if !check_trust() {
        return false;
    }
    if let Some(name) = rival() {
        err!(
            "hanyeong: {name} 이(가) 돌고 있습니다. 함께 돌면 서로의 키를 주고받으므로 먼저 종료하세요"
        );
        return false;
    }
    let Some(home) = crate::install::home() else {
        err!("hanyeong: 홈 폴더를 찾지 못했습니다");
        return false;
    };
    if let Err(error) = crate::layouts::load(&home, &mut keys) {
        err!("hanyeong: 키보드 설정을 읽지 못했습니다: {error}");
        return false;
    }
    // 탭을 먼저 붙인다. 매핑부터 걸면 그 사이의 누름이 뗄 때 전환된다.
    let Some(tap) = Tap::install_with_diagnostics(keys.target, diagnostics) else {
        err!("hanyeong: 이벤트 탭을 만들지 못했습니다");
        return false;
    };
    if !tap.realtime() {
        err!(
            "hanyeong: 탭 스레드를 실시간 우선순위로 올리지 못했습니다. 기기가 바쁘면 전환이 늦을 수 있습니다"
        );
    }
    let Some(mut app) = new_app(keys) else {
        return false;
    };
    if !app.edits.is_empty() {
        if !app.remove_all() {
            return false;
        }
        app.edits.clear();
    }
    if let Err(error) = hotkey::claim(app.keys.target.key_code()) {
        err!("hanyeong: {error}");
        undo(&app);
        return false;
    }
    let source = tap.watch_input_source();
    app.layer = Some(tap.layer_control());
    drop(app.apply_all());
    out!(
        "hanyeong: 준비됐습니다 ({} → {})",
        app.keys.source.name(),
        app.keys.target.name()
    );
    let tray = Tray::install(&tap);
    source.refresh();
    if tray.is_none() {
        err!("hanyeong: 메뉴바 아이콘을 올리지 못했습니다. 아이콘 없이 계속합니다");
    }
    let app = Rc::new(RefCell::new(app));
    if tray.is_some() {
        settings::bind(Rc::clone(&app) as Rc<RefCell<dyn Editor>>);
    }
    let mut running = Running {
        source,
        app: &app,
        tap: &tap,
        lag: Lag::default(),
        secure: SecureWatch::new(),
    };
    running.check_secure();
    let ran = session::run(&mut running, IDLE_MS, tray.as_ref());
    // 메뉴 종료나 SIGTERM도 실행 중인 저장이 끝난 뒤 최종 기록을 사용해 복원한다.
    if let Some(Err(error)) = app.borrow_mut().finish() {
        err!("hanyeong: 종료 중 설정 저장 실패: {error}");
    }
    let mut total = running.lag;
    drop(tray);
    let stats = tap.stop();
    total.add(&stats.lag);
    out!(
        "hanyeong: 전환 {}번, 폭주 차단 {}번, 탭 꺼짐 {}번",
        stats.switches,
        stats.storms,
        stats.disabled
    );
    report_lag(&total);
    report_diagnostics(&stats.diagnostics);
    let undone = undo(&app.borrow());
    if let Err(error) = &ran {
        err!("hanyeong: {error}");
    }
    ran.is_ok() && undone
}

pub fn restore(keys: Keys) -> bool {
    if running("hanyeong") > 0 {
        err!("hanyeong: 실행 중인 hanyeong 이 있습니다. 그것을 종료하면 스스로 되돌립니다");
        return false;
    }
    new_app(keys).as_ref().is_some_and(undo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hanyeong_core::mapping::Pair;

    fn editor() -> App {
        App {
            pending: None,
            keys: Keys::default(),
            layer: None,
            edits: Vec::new(),
            refused: Vec::new(),
            recheck: Recheck::new(),
        }
    }

    fn profile() -> update::Result<Profile> {
        Profile::parse("08ac:0301,right-alt=hangul,menu=fn").ok_or("모델 설정 오류")
    }

    #[test]
    fn only_one_save_until_completion_even_when_disconnected() -> update::Result<()> {
        let mut app = editor();
        app.start_save(
            profile()?,
            |save, _| {
                assert_eq!(std::thread::current().name(), Some("hanyeong-save"));
                assert!(save.keys.has_fn());
                Ok(Applied {
                    attached: false,
                    layer_active: false,
                })
            },
            || {},
        )?;
        assert!(app.keys().profiles.is_empty());
        assert_eq!(app.apply(profile()?), Err("이미 저장 중입니다."));
        // 종료 시에도 완료 통지를 기다리지 않고 같은 경로로 결과를 회수한다.
        assert_eq!(app.finish(), Some(Ok(false)));
        assert_eq!(app.keys().profiles, [profile()?]);
        assert_eq!(app.finish(), None);
        Ok(())
    }

    #[test]
    fn failed_save_keeps_keys_and_retains_unresolved_edits_for_exit() -> update::Result<()> {
        const EDIT: Edit = Edit {
            id: 11,
            pair: Pair { src: 1, dst: 2 },
            previous: None,
        };
        let mut app = editor();
        app.start_save(
            profile()?,
            |save, _| {
                save.edits.push(EDIT);
                Err("복구 실패")
            },
            || {},
        )?;
        assert_eq!(app.finish(), Some(Err("복구 실패")));
        assert!(app.keys().profiles.is_empty());
        assert_eq!(app.edits, [EDIT]);
        app.start_save(
            profile()?,
            |save, _| {
                assert_eq!(save.edits, [EDIT]);
                Ok(Applied {
                    attached: true,
                    layer_active: true,
                })
            },
            || {},
        )?;
        assert_eq!(app.finish(), Some(Ok(true)));
        assert!(app.keys().has_fn());
        Ok(())
    }
}
