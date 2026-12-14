# 측정 기록

## 2026-11-16: 첫 구현과 gksdud 2.1.1 의 비교

기기: MacBook(Apple Silicon, 8 CPU), macOS 27.2(26B123), rustc 1.100.0, 릴리스 프로필
(`opt-level=3`, thin LTO, `panic=abort`, strip).

**기기 상태가 나빴다.** 재는 내내 다른 작업(OrbStack 가상 머신 CPU 315%)이 돌아 `uptime` 의 부하
평균이 181~511 이었고, 화면은 잠겨 있었다(gksdud 가 잠금 중에 자기 키 매핑을 걷어 둔 상태였다).
시간 값은 참고로만 읽는다.

### 잰 것

| 항목 | gksdud 2.1.1 | hanyeong | 어떻게 쟀나 |
|---|---|---|---|
| 실행 파일 크기 | 3,284,928 B | 416,544 B (12.7%) | `ls -l` (`/Applications/gksdud.app/Contents/MacOS/gksdud`, `target/release/hanyeong`) |
| 설치 크기 | 3.7 MB (앱 번들) | 0.4 MB (실행 파일 하나) | `du -sh` |
| 메모리(phys_footprint) | 30 MB | 못 쟀다 | `footprint <pid>`. 5일 3시간 켜져 있던 프로세스 |
| RSS | 14.9 MB | 못 쟀다 | `ps -o rss` |
| 스레드 | 4 | 못 쟀다 | `top -stats threads` |
| 가만히 둔 60초의 CPU 시간 | 0.30 초 | 못 쟀다 | `top -l 1 -stats time` 을 `sleep 60` 앞뒤로. 화면 잠금 중 |
| 같은 60초의 문맥 전환 | 1,328 회 | 못 쟀다 | `top -stats csw` 의 차이 |
| 켜진 뒤의 평균 CPU | 0.53% (39분 32초 / 5일 3시간 41분) | 못 쟀다 | `ps -o time,etime` |
| 전환 지연, 키 통과 지연 | 못 쟀다 | 못 쟀다 | `hanyeong probe`. 아래 참고 |
| 깨끗한 릴리스 빌드 | (재지 않음) | 12 초, `target/` 1.6 MB | `cargo clean` 뒤 `cargo build --release --locked -p hanyeong` |

hanyeong 의 실행 중 값과 두 도구의 지연을 재지 못한 이유:

- 이 셸에 접근성 권한이 없다(`hanyeong status` 가 `접근성 권한: 없음`). `run` 과 `probe` 는 이벤트 탭을
  만들고 키 이벤트를 보내야 해서 시작하지 못한다.
- gksdud 가 돌고 있다. 함께 돌면 서로의 키를 주고받으므로 `run` 이 거부한다.
- 화면이 잠겨 있었다. 잠금 화면에서는 키 이벤트가 탭에 오지 않는다.

권한을 주고 gksdud 를 끈 뒤 화면이 열린 상태에서 아래를 돌리면 표의 빈칸이 채워진다.

```sh
tools/measure_live.sh gksdud outputs/live-gksdud        # gksdud 가 켜진 채로
# gksdud 종료 → 아무 도구도 없는 상태
tools/measure_live.sh none outputs/live-none
./target/release/hanyeong run &                         # 다른 터미널에서
tools/measure_live.sh hanyeong outputs/live-hanyeong
```

### 구조에서 오는 차이 (재지 않았다. 코드에서 읽은 것이다)

- gksdud 는 1초마다 키 매핑을 훑는다(원본 `docs/tricks.md` "1초마다 매핑을 확인"). 위의 60초에
  0.30초라는 CPU 시간에는 이것이 들어 있을 것이다. hanyeong 은 30초에 한 번, 그리고 키보드가 붙었을
  때만 확인한다(`crates/hanyeong-core/src/recheck.rs`).
- gksdud 의 탭은 키 누름·뗌, 수정키 변화, 마우스 누름 세 종류를 받는다(원본 `main.swift:914`).
  hanyeong 의 탭은 키 누름·뗌만 받고, 대상 키가 아니면 키 코드 하나를 읽고 돌려준다
  (`crates/hanyeong-mac/src/tap.rs` 의 `callback`).

### 권한 없이 실제로 돌려 본 것

```
$ ./target/release/hanyeong status
한영 키: right-command → f19
접근성 권한: 없음
hanyeong 실행 중: 0
gksdud 실행 중: 1
입력 소스 단축키(60): [65535, 80, 0], 켜짐 true, 대상 F-키로 맞춰져 있음
키보드 0x100000a0e Apple Internal Keyboard / Trackpad: 한영 키 매핑 없음
키보드 0x100000ef9 Flow2@Lofree: 한영 키 매핑 없음
키보드 0x100000ef2 Flow2@Lofree: 한영 키 매핑 없음
키보드 3 대 가운데 0 대에 걸려 있음

$ ./target/release/examples/smoke session
SIGTERM 보냄: Ok(ExitStatus(unix_wait_status(0)))
런 루프 종료: Ok(()), 확인 3번
PASS

$ ./target/release/examples/smoke mapping
키보드 0x100000a0e: 전 [], 쓰기 true, 중 Some([Pair { src: 30064771187, dst: 30064771187 }]), 되돌리기 true, 후 Some([])
PASS
```

단축키 읽기, 키보드 목록, 키 매핑 읽기·쓰기·되돌리기, 타이머·IOKit 알림 등록·종료 신호는 확인했다.
`hidutil property --get UserKeyMapping` 이 같은 세 키보드를 보여 주고, 예제 뒤에 매핑이 비어 있었다.

**돌려 보지 못한 코드**: 이벤트 탭 콜백과 누름·뗌 다시 보내기(`tap.rs`), 단축키 쓰기와
`activateSettings` 호출(`hotkey.rs` 의 `write`. 지금은 이미 F19 라 쓰는 길을 타지 않는다),
`probe.rs` 전부. 쓰기만 했다.

## 2026-11-16 (이어서): 실기기 측정

첫 구현의 릴리스 빌드. 접근성 권한이 있는 터미널 패널에서 `tools/measure_live.sh` 로 쟀다.
gksdud 는 5일 넘게 켜져 있던 프로세스이고 hanyeong 은 막 띄운 것이다. 부하 평균은 재는 동안
50~84 였다(OrbStack). **지연 값은 잡음이 크다**: 같은 측정의 최소와 중앙값이 3~6배 벌어진다.

| 항목 | gksdud 2.1.1 | 도구 없음 | hanyeong | 비고 |
|---|---|---|---|---|
| 메모리(phys_footprint) | 30 MB | | 3.3 MB (11%) | `footprint`. 최대치는 31 MB / 3.5 MB |
| RSS | 17.6 MB | | 7.5 MB | `ps -o rss` |
| 스레드 | 4 | | 2 | `top -stats threads`(`ps -M` 은 5 / 2) |
| 60초의 CPU 시간 | 0.49 초 | | 0.11 초 | `top -stats time` 의 차이. 한 번씩만 쟀다 |
| 같은 60초의 문맥 전환 | 3,551 회 | | 2,179 회 | 그동안 키 입력이 있었는지는 통제하지 못했다 |
| 키 통과 지연, 중앙값 | 5.350 ms | 2.783 ms | 3.286 ms | `probe --mode passthrough --count 300`, 놓침 0 |
| 키 통과 지연, 최소 | 0.912 ms | 0.562 ms | 0.886 ms | |
| 키 통과 지연, p90 | 13.786 ms | 7.774 ms | 9.817 ms | |
| 전환 지연 | 판단 못 함 | | 판단 못 함 | 아래 |

읽는 법:

- 메모리와 스레드는 부하와 무관하고 차이가 크다. hanyeong 이 약 9분의 1 이다.
- 키 통과 지연은 세 측정을 차례로(동시에가 아니라) 쟀고 부하가 계속 바뀌었다. "도구 없음"보다
  hanyeong 이 0.5 ms, gksdud 가 2.6 ms 더 걸린 것으로 나왔지만, 이 차이가 도구 때문인지 그 순간의
  부하 때문인지 이 한 번으로는 가를 수 없다. 조용한 기기에서 번갈아 여러 번 재야 한다.
- CPU 시간은 한 번씩만 쟀다. 방향(hanyeong 이 적다)은 1초 훑기가 없다는 구조와 맞지만 배율을 말할
  근거는 아니다.

### 전환 지연은 재지 못했다

`probe --mode switch` 는 F19 를 누르고 `TISNotifySelectedKeyboardInputSourceChanged` 알림을 기다린다.
두 도구 모두에서 대부분 1초 안에 알림이 오지 않았다: gksdud 40번 중 26번, hanyeong 40번 중 29번,
다시 잰 20번 중 14번. hanyeong 은 처음 6~8번만 연달아 잡히고(84~133 ms) 그 뒤로 끊겼다.
hanyeong 자신의 집계는 `전환 43번`(probe 40번 + 그 밖 3번)이었으므로 탭은 누름을 받아 다시 보냈다.
알림이 오지 않은 것이 실제로 전환이 안 된 것인지, 알림이 빠진 것인지는 확인하지 못했다. 이 측정
방법을 믿을 수 없으므로 전환 지연의 숫자는 내지 않는다. 다음에는 알림 대신 입력 소스를 직접
읽어(`TISCopyCurrentKeyboardInputSource`) 확인해야 한다.

### 실기기에서 처음 돌려 확인한 코드

- `hanyeong run`: 단축키 60번을 ⌃Space `[32, 49, 262144]` 에서 F19 `[65535, 80, 0]` 로 쓰고
  (`hotkey.rs` 의 쓰는 길), 키보드 3대에 매핑을 걸고, `준비됐습니다` 까지 갔다.
- SIGTERM 으로 끝내자 `키보드 3 대의 키 매핑을 되돌렸습니다`, `입력 소스 단축키를 원래대로
  되돌렸습니다` 가 나왔고, `status` 가 단축키 `[32, 49, 262144]`, 매핑 0대를 보여 줬다. 두 번 반복했다.
- gksdud 를 정상 종료(`osascript … to quit`)하면 gksdud 도 자기 것을 되돌린다. 그 뒤에 hanyeong 을 띄웠다.
- 사용자가 우측 ⌘ 으로 직접 전환해 보고 "잘 돼"라고 확인했다(2026-11-16, 첫 구현의 빌드).
  툴팁 상자가 사라졌는지는 따로 묻지 않았고, hanyeong 은 화면에 그리는 것이 없다.

### 알려진 문제: 바쁜 기기에서 폭주 차단이 잘못 걸린다

측정 중 `폭주 차단 1번`이 두 번 나왔다(probe 의 누름 간격은 250~400 ms 였다). `PressGate` 에 넣는
시각이 콜백이 불린 시각이라, hanyeong 이 CPU 를 못 받아 밀린 누름들이 한꺼번에 도착하면 60 ms 안의
여섯 번으로 보인다. 그러면 2초 동안 F19 를 그대로 통과시킨다(전환은 되지만 뗄 때 된다).

이벤트가 만들어진 시각(`CGEventGetTimestamp`)으로 바꿔 봤으나 되돌렸다: 합성 이벤트의 그 값은
단위가 달라 보였고(400 ms 간격의 누름 20번에서 다시 폭주 1번), 값이 0 인 이벤트는 계속 폭주로
보이게 된다. 고치려면 두 시각을 모두 넣어 둘 다 구간 안일 때만 폭주로 보아야 한다
(`hanyeong-core` 의 판단이 바뀌는 변경이다).

## 2026-11-16 (이어서): 폭주 차단 오판 수정

`PressGate` 가 도착 시각과 만든 시각을 둘 다 보고, 둘 다 60 ms 구간 안일 때만 폭주로 본다
(`crates/hanyeong-core/src/press.rs` 의 `storm`). 탭은 `CGEventGetTimestamp` 를 함께 넘긴다.

- 재현 테스트 `presses_that_were_delayed_and_arrive_together_are_not_a_storm` 는 고치기 전에
  실패했다(`left: Pass, right: Switch`). 고친 뒤 통과한다. 합성 이벤트(만든 시각 0, 틱 단위)와
  본뜬 이벤트의 주고받기를 다루는 테스트 둘을 함께 넣었다. Rust 테스트 40건 통과.
- **실기기 확인은 하지 못했다.** 고친 빌드를 띄우고 `probe --mode switch --count 20` 을 돌렸으나
  화면이 잠겨 있어(`CGSSessionScreenIsLocked = true`) 키 이벤트가 탭에 오지 않았다: probe 는 20번 모두
  놓쳤고 hanyeong 의 집계는 `전환 0번, 폭주 차단 0번`이었다. 이 실행은 수정에 대해 아무것도 말해
  주지 않는다. 띄우기·되돌리기·다시 띄우기는 이 빌드에서도 됐다.

## 2026-11-16 (이어서): 메뉴바 아이콘과 로그인 자동 실행

`run` 이 메뉴바에 `한` 아이콘을 올린다(`crates/hanyeong-mac/src/tray.rs`). 메뉴는 `일시정지`/`다시 켜기`와
`hanyeong 종료`. 툴팁은 없다. `tools/install.sh` 가 `~/Applications/hanyeong.app` 으로 묶어 임시 서명하고
LaunchAgent `dev.hanyeong` 으로 등록한다.

| 항목 | 아이콘 없음(첫 구현) | 아이콘 있음 | gksdud 2.1.1 |
|---|---|---|---|
| 메모리(phys_footprint) | 3.3 MB | 12 MB | 30 MB |
| 스레드 | 2 | 6 | 4 |
| 실행 파일 크기 | 416,544 B | 417,168 B | 3,284,928 B |

띄운 지 5초 뒤에 `footprint`, `top -stats threads` 로 한 번 쟀다. AppKit 을 불러오는 값이다.

실제로 돌려 본 것: 터미널에서 띄워 `준비됐습니다` 까지 갔고, SIGTERM 으로 AppKit 의 이벤트 루프가
끝나 매핑과 단축키를 되돌렸다. `tools/install.sh` 뒤 `launchctl print` 가 `state = running` 이고,
로그에 접근성 권한을 기다린다는 줄이 나왔다(번들은 터미널과 따로 권한을 받아야 한다).

**확인하지 못한 것**: 아이콘이 실제로 보이는지, 메뉴의 일시정지와 종료가 동작하는지(화면을 볼 수단이
없다), 번들에 권한을 준 뒤의 동작, 재부팅·재로그인 뒤 자동으로 뜨는지.

## 2026-11-16 (이어서): 설치본이 권한을 받지 못한 문제

사용자가 설치 뒤 "한영 전환이 안 되고, 아이콘도 아무 화면도 보이지 않는다"고 알렸다. 설치본은
`접근성 권한이 없습니다 … 10분 동안 기다립니다` 를 남기고 프로세스 안에서 기다리고만 있었고
(`launchctl print`: `runs = 1`, `state = running`), 권한이 없으면 매핑도 아이콘도 올리지 않았다.
같은 빌드를 권한 있는 터미널에서 띄우자 전환이 됐고 사용자가 `한` 아이콘이 보인다고 확인했다:
아이콘 코드는 정상이고 문제는 설치본의 권한이다.

고친 것(`crates/hanyeong/src/app.rs` 의 `check_trust`, `tools/install.sh`): 권한이 없으면 한 번만 손쉬운
사용 화면을 열고(`trust.prompted` 로 기억), 5초 쉬고 실패로 끝낸다. LaunchAgent 는
`KeepAlive = {SuccessfulExit = false}`, `ThrottleInterval = 10` 으로 다시 띄운다. 권한 확인을 경쟁 도구
확인보다 먼저 한다.

**아직 풀리지 않았다.** 다시 설치한 뒤 9분 동안 60번 다시 떴지만 매번 권한이 없었다
(`runs = 60`, `last exit code = 1`). 사용자가 그동안 목록에서 켰는지는 모른다. 접근성 권한 목록은
읽을 수 없었다(`TCC.db: authorization denied`). 켰는데도 이렇다면 임시 서명한 번들을 launchd 가 직접
띄울 때 권한이 다른 대상에 붙는 것이고, 그때는 고정 서명이나 `open -a` 로 띄우는 길을 봐야 한다.

## 2026-11-16 (이어서): 설치본의 권한 문제의 원인과 해결

원인은 손쉬운 사용 목록에 남은 옛 등록이었다. 첫 설치의 빌드로 `dev.hanyeong` 이 등록된 뒤 내용이
바뀐 빌드를 다시 설치했고, 임시 서명한 앱의 권한은 그 빌드에 묶여 있어 맞지 않았다. 사용자가 앱을
목록에 다시 더해도 그대로였다(`open -a … --args status` 로 띄운 설치본이 `접근성 권한: 없음`).
사용자가 `tccutil reset Accessibility dev.hanyeong` 을 돌리고 다시 더하자 같은 확인이
`접근성 권한: 있음` 이 됐다.

그 뒤 터미널 쪽을 끄고 LaunchAgent 를 올리자 설치본(`~/Applications/hanyeong.app/Contents/MacOS/hanyeong run`)
이 키보드 3대에 매핑을 걸고 `준비됐습니다` 를 남겼다. `status`: 단축키 `[65535, 80, 0]`, 3대 중 3대.
재부팅·재로그인 뒤에 뜨는지는 아직 보지 못했다.

앱 아이콘을 만들었다(`assets/icon.svg` → `tools/make_icon.py` → `assets/AppIcon.icns`). 설치 스크립트가
번들에 넣는다. **아직 설치본에는 들어가 있지 않다**: 번들 내용이 바뀌면 권한이 다시 풀리기 때문에,
다시 설치할지는 사용자가 정한다.

## 2026-11-16 (이어서): 고정 서명

`tools/setup_signing.sh --create` 로 자체 서명 인증서 `hanyeong Local Signing`(SHA-1
`4D61CDA1…65FEE3`, 코드 서명 전용, 10년)을 로그인 키체인에 만들었다(사용자가 실행). 시스템의 신뢰
설정은 바꾸지 않았다: `security find-identity -p codesigning` 의 "valid" 목록에는 없지만, SHA-1 로
고르면 `codesign` 이 서명한다(키체인 질문 없이).

그 서명의 지정 요구사항:
`identifier "dev.hanyeong" and certificate leaf = H"4d61cda13513c79cf33e6b21acafe025ee65fee3"`.
빌드 내용이 아니라 인증서에 묶인다.

임시 서명에서 바꾸며 권한이 한 번 풀렸고, 사용자가 `tccutil reset` 뒤 다시 더했다. 그 뒤 두 번 확인했다.

| 시험 | CDHash | 설치본 로그 |
|---|---|---|
| 다시 더한 직후 | (기록 안 함) | `준비됐습니다` |
| Info.plist 의 버전을 `0.1.0-resign-test` 로 바꿔 재서명, `launchctl kickstart -k` | `d74ddf69…` | `준비됐습니다` |
| `tools/install.sh` 로 다시 설치(버전 `0.1.0` 으로 돌아감) | `e53ccedf…` | `준비됐습니다` |

내용(CDHash)이 바뀐 두 번 모두 권한을 다시 받지 않고 한영 키를 걸었다. 코드를 고쳐 다시 빌드한 경우는
아직 시험하지 않았지만, 지정 요구사항에 코드의 해시가 들어 있지 않으므로 같다고 본다(추론).

앱 아이콘(`assets/AppIcon.icns`)이 번들에 들어갔다. 손쉬운 사용 목록과 Finder 에서 보이는지는 사용자가
본다.

## 2026-11-16 19:42: 설치본(아이콘, 고정 서명)의 유휴 자원

부하 평균 5.33(이날 처음으로 조용했다). 설치본은 42분 26초째, 그동안 CPU 1.54초(평균 0.06%).
`footprint` 12 MB, RSS 9.9 MB, 스레드 3. 60초 가만히 둔 앞뒤: CPU 1.53초 → 1.54초(0.01초), 문맥 전환
21,335 → 21,408(73회). 사용자가 그동안 타자했는지는 통제하지 못했다.

gksdud 의 같은 측정(위, 부하 평균 66~180)은 0.30~0.49초, 1,328~3,551회였다. 조건이 달라 배율은 말하지
않는다. 같은 조건에서 번갈아 재는 것은 아직 하지 않았다.

## 2026-11-16 20:08: 번갈아 잰 비교 (`tools/compare_live.sh`)

같은 기기에서 gksdud 2.1.1 → 도구 없음 → hanyeong 설치본(고정 서명, 아이콘 포함)을
3바퀴 번갈아 돌렸다(20:08~20:15). 도구마다 띄우고 6초 뒤에 쟀다. 부하 평균은 23~91 로 바뀌었다.
`status` 로 각 상태를 확인했다: 두 도구일 때 단축키 F19·키보드 3대 매핑, 없음일 때 ⌃Space·매핑 0대.
산출물은 `outputs/compare-1/`(커밋하지 않음).

| 지표 | 바퀴 | gksdud | 도구 없음 | hanyeong |
|---|---|---|---|---|
| 메모리(phys_footprint) | 1 / 2 / 3 | 28 / 28 / 27 MB | | 12 / 12 / 12 MB |
| 가만히 둔 30초의 CPU 시간 | 1 / 2 / 3 | 0.29 / 0.16 / 0.16 초 | | 0.01 / 0.00 / 0.00 초 |
| 같은 30초의 문맥 전환 | 1 / 2 / 3 | 2,031 / 979 / 903 회 | | 67 / 30 / 18 회 |
| 띄운 뒤 6초까지 쓴 CPU | 1 / 2 / 3 | 1.77 / 1.46 / 1.45 초 | | 0.55 / 0.51 / 0.38 초 |
| 키 통과 지연 중앙값(200회) | 1 / 2 / 3 | 4.38 / 4.81 / 2.02 ms | 4.68 / 3.08 / 2.34 ms | 2.92 / 2.59 / 3.45 ms |
| 키 통과 지연 p90 | 1 / 2 / 3 | 11.0 / 11.3 / 7.0 ms | 8.9 / 7.2 / 7.2 ms | 7.9 / 8.8 / 8.3 ms |

읽는 법:

- 유휴 CPU 와 문맥 전환은 세 바퀴 모두 같은 방향이고 차이가 크다. hanyeong 은 30초에 CPU 0.01초 이하,
  문맥 전환 18~67회. gksdud 는 0.16~0.29초, 903~2,031회. 1초마다 매핑을 훑는지의 차이와 맞는다.
- 메모리는 세 바퀴 모두 gksdud 27~28 MB, hanyeong 12 MB.
- **키 통과 지연은 가를 수 없다.** "도구 없음"이 세 바퀴 중 한 번도 일관되게 가장 빠르지 않았다
  (3바퀴째는 gksdud 가 가장 빨랐다). 차이가 바퀴 사이의 잡음보다 작다.
- **전환 지연은 재지 못했다.** 합성한 F19 를 넣으면, 도구가 다시 보내는 누름(원래 이벤트의 복사본)에
  측정 프로그램의 사용자 데이터와 프로세스 번호가 그대로 남는다(측정 탭에서 본 값: 누름 7개가 모두
  측정 프로세스의 번호). 그래서 도구가 자기 누름을 알아보지 못하고 스스로 주고받는다: hanyeong 은 한
  번의 누름에 5번 전환하고 폭주 차단으로 끊었다(`전환 5번, 폭주 차단 1번`). gksdud 도 같은 방식으로
  다시 보내지만 폭주 차단이 없어 이 시험은 돌리지 않았다. 사람이 누르는 실제 키에서는 이 일이 없다는
  것은 사용 중 확인뿐이다.

### 알게 된 약점

hanyeong 은 다시 보내는 누름을 받은 이벤트의 복사본으로 만들고 사용자 데이터로 자기 것을 알아본다.
받은 이벤트를 다른 프로그램이 합성해 보냈으면 그 표시가 덮이지 않는다. 자기 이벤트 소스를 만들어
(`CGEventSourceCreate` + `CGEventSourceSetUserData`) 새 이벤트를 보내고, 보낸 프로세스 번호로도
알아보면 고쳐질 것이다(시험하지 않았다).

## 2026-11-16 20:43: 자기 누름을 알아보는 방식 수정

다시 보내는 누름을 받은 이벤트의 복사본이 아니라 우리 이벤트 소스(`CGEventSourceCreate(HIDSystemState)`
+ `CGEventSourceSetUserData`)로 새로 만든다. 자기 것인지는 사용자 데이터와 보낸 프로세스 번호(필드 41)로
본다(`crates/hanyeong-core/src/press.rs` 의 `is_ours`, `crates/hanyeong-mac/src/tap.rs` 의 `pulse`).

- 회귀 테스트 3건(`is_ours` 두 건, 표시를 잃은 우리 누름이 한 누름 한 전환으로 남는지 한 건). Rust 테스트 43건.
- 실기기: 고친 빌드를 `tools/install.sh` 로 설치했다. 고정 서명이라 **코드가 바뀐 빌드인데도 권한이
  유지됐다**(앞에서 추론으로 남긴 것을 이번에 확인했다). 측정 프로그램이 합성한 F19 를 넣었을 때:

  | | 넣은 누름 | hanyeong 의 집계 |
  |---|---|---|
  | 고치기 전(`react` 측정의 첫 시도) | 2 번 | `전환 5번, 폭주 차단 1번` |
  | 고친 뒤 | 20 번 | `전환 20번, 폭주 차단 0번, 탭 꺼짐 0번` |

- 새 측정 `probe --mode react`: F19 를 넣고, 다른 프로세스가 보낸 F19 누름(도구가 다시 보낸 것)이 세션
  머리를 지나기까지. 고친 hanyeong 에서 20번 모두 잡혔다: 최소 0.53 ms, 중앙값 5.59 ms, p90 10.66 ms,
  최대 368.95 ms(부하 평균 150). gksdud 2.1.1 은 받은 이벤트의 복사본을 다시 보내므로 이 측정으로 잴 수
  없고, 폭주 차단이 없어 돌리지 않았다. 그래서 **전환 반응을 두 도구 사이에서 견준 숫자는 여전히 없다.**

## 2026-11-17 10:30: 단축키 60번의 판단을 core 로 옮긴 뒤의 실기기 확인

`hotkey.rs` 가 하던 판단(원래 값을 남길지, 되돌릴지 잊을지)을 `hanyeong_core::shortcut` 의
`claim`·`release` 로 옮겼다. 동작은 바꾸지 않았다. 순서를 실제 판단 코드로 재생해 시험할 수 있게
하려는 것이다.

- 재생 테스트: 열린 발견 3건이 실제 판단 코드에서 재현됐다(`#[ignore]`).
- 실기기(`tools/install.sh` 로 설치, 고정 서명이라 권한 유지):

  | 한 일 | 본 것 |
  |---|---|
  | 설치 전 | 60번 `[65535, 80, 0]`, `dev.hanyeong` 에 표시와 원래 값 `[32, 49, 262144]` |
  | 새 빌드를 띄움 | `준비됐습니다`, 60번 `[65535, 80, 0]`, 키보드 3대 |
  | 새 빌드를 멈춤(`launchctl bootout`) | `입력 소스 단축키를 원래대로 되돌렸습니다`, 60번 `[32, 49, 262144]`, 매핑 0대, `dev.hanyeong` 은 빈 사전 |
  | 꺼진 채로 `hanyeong restore` | 60번 그대로 `[32, 49, 262144]`, 종료 코드 0 |
  | 다시 띄움 | 60번 `[65535, 80, 0]`, `dev.hanyeong` 에 표시와 원래 값 `[32, 49, 262144]`, 키보드 3대 |

  되돌리기(`Release::Restore`), 손대지 않기(`Release::Untouched`), 남기고 쓰기(`Claim::Write { keep: true }`)
  의 세 길을 새 코드로 지났다. 강제 종료 뒤의 길(`Claim::Already`, `Release::Forget`)은 실기기에서
  돌리지 않았다. 사용자의 단축키를 건드리는 시험이라 재생 테스트로만 확인했다.
- `probe --mode react` 는 돌리지 않았다. 입력 소스를 실제로 바꾸는 측정이고, 이번에 탭과 다시 보내는
  코드는 바뀌지 않았다.
- **키 통과 지연은 재지 못했다.** `probe --mode passthrough --count 100` 이 `100 번 모두 시간 안에 결과가
  없었습니다` 로 끝났다. 화면이 잠겨 있었다(`CGSSessionScreenIsLocked = true`, 부하 평균 291). 잠긴
  동안에는 키 이벤트가 탭에 오지 않는다(2026-11-16 에도 같았다). 이 실행은 이번 변경에 대해 아무것도
  말해 주지 않는다. 이번에 탭의 콜백은 바뀌지 않았다.

## 2026-11-17 10:53: 단축키 60번의 복원을 고친 뒤 (발견 3건)

강제 종료가 섞인 순서에서 단축키가 잘못 되돌아가는 세 길을 고쳤다. 표시와 원래 값을 따로 남기던 것을, 써 넣은
F-키들과 원래 값을 담은 값 하나(`shortcut60.record`)로 한 번에 남긴다(`crates/hanyeong-mac/src/kept.rs`).
우리 값인지는 그 기록으로 판단하고(`shortcut::Written`), 60번이 우리 값이 아니면 남은 기록을 믿지 않는다.
`hotkey::release` 는 이제 `--target` 을 받지 않는다.

- 테스트: Rust 53건 통과, 무시 0건(core 35, 재생 9, mac 9). 고치기 전에 `#[ignore]` 로 실패하던 재현
  테스트 셋이 이제 통과한다.
- 고친 곳 셋을 사본에서 되돌리면 재생 테스트가 `KeptIsLatest`, `KeptWhileOurs`, `OursOrTheirs` 에서
  실패한다.
- 실기기. 강제 종료는 `launchctl kill SIGKILL` 뒤 곧바로 `bootout` 으로 다시 뜨지 않게 했다.

  | 한 일 | 60번 | `dev.hanyeong` |
  |---|---|---|
  | 옛 빌드(판단을 core 로 옮긴 빌드)가 도는 상태 | `[65535, 80, 0]` | 옛 형식: 표시, 원래 값 `[32, 49, 262144]` |
  | 옛 빌드를 SIGKILL | `[65535, 80, 0]` | 옛 형식 그대로 |
  | 고친 빌드를 설치해 띄움 | `[65535, 80, 0]`, `준비됐습니다` | 옛 형식 그대로(쓸 것이 없다) |
  | 고친 빌드를 정상 종료 | `[32, 49, 262144]`, `원래대로 되돌렸습니다` | 빈 사전 |
  | 다시 띄움 | `[65535, 80, 0]` | 새 형식: `written = (80)`, `original = [32, 49, 262144]` |
  | 고친 빌드를 SIGKILL | `[65535, 80, 0]` | 새 형식 그대로 |
  | `hanyeong restore --target f18` | `[32, 49, 262144]`, `원래대로 되돌렸습니다` | 빈 사전 |
  | `hanyeong restore` | 키보드 3대의 키 매핑을 걷음 | |
  | 다시 띄움 | `[65535, 80, 0]`, 키보드 3대 | 새 형식 |

  옛 형식의 기록으로 되돌리기, 새 형식으로 남기기, 강제 종료 뒤 다른 `--target` 으로 되돌리기(발견 2 의
  길)를 실제 설정으로 지났다. 고치기 전 코드에서는 일곱째 줄이 `그 뒤에 바뀌어 있어 그대로 둡니다` 로
  끝나고 60번이 F19 에 남았을 길이다(그때의 코드로 실기기에서 돌려 보지는 않았다. 재생 테스트로만 봤다).
- 돌리지 못한 것: 발견 1(강제 종료 뒤 사용자가 단축키를 직접 바꾸는 길)과 발견 3(쓰기 사이에서 죽는
  길)은 실기기에서 만들지 않았다. `probe` 는 돌리지 않았다: 화면이 잠겨 있고, 탭과 다시 보내는 코드는
  바뀌지 않았다.

## 2026-11-26 16:03: 탭을 전용 스레드로 옮기고 우선순위를 올린 뒤

사용자 보고: 기기가 바쁠 때 가끔 한영 전환이 바로 되지 않는다.

조사할 때의 기기 상태(15:52): 부하 평균 63~102(CPU 8개), 스왑 20 GB 중 19.3 GB 사용. 설치본은 메모리
17.9 MB 가운데 17.0 MB 가 스왑에 나가 있었다(`vmmap -summary`). 전환을 하는 시스템 프로세스도 대부분
나가 있었다: TextInputMenuAgent 19.5 MB, TextInputSwitcher 9.4 MB, KoreanIM 7.6 MB. 탭 콜백이 돌던
메인 스레드의 우선순위는 31 이었고, CPU 를 쓰던 다른 프로세스들은 46~47 이었다. 지난 실행들의 `탭 꺼짐`
은 모두 0번이었다(콜백이 시스템의 제한 시간을 넘긴 적은 없다).

바꾼 것(`crates/hanyeong-mac/src/tap.rs`):

- 탭을 전용 스레드 `hanyeong-tap` 의 런 루프에서 돌린다. 메인 스레드의 30초마다의 매핑 확인과 AppKit
  처리가 길어져도 한영 키가 그것을 기다리지 않는다.
- 그 스레드의 QoS 를 `USER_INTERACTIVE` 로 요청한다. **실제로는 37 이 됐다**(`ps -M`, 47 이 아니다).
  앞에 있지 않은 앱의 스레드는 사용자 입력 QoS 를 받지 못하고 한 단계 낮춰지는 것으로 보인다(추론).
  31 → 37.
- 탭이 사는 동안 `NSProcessInfo beginActivityWithOptions:` 로 App Nap 과 타이머 묶기를 끈다
  (`UserInitiatedAllowingIdleSystemSleep | LatencyCritical`). `pmset -g assertions` 에 hanyeong 이 없다:
  잠자기는 막지 않는다. App Nap 이 실제로 걸려 있었는지와 꺼졌는지는 root 권한이 없어 보지 못했다.
- 메뉴의 일시정지는 원자 변수로 탭 스레드에 알린다. 통계는 `Tap::stop` 이 스레드를 멈추고 받아 온다.

옛 빌드(0.1.2)와 새 빌드를 `hanyeong install` 로 번갈아 설치하며 2바퀴 쟀다. probe 는 새 빌드의 것을
터미널 패널에서 돌렸다.

| 바퀴 | 빌드 | 부하 평균(1분) | react 중앙값 / p90 / 최대(20회) | passthrough 중앙값 / p90 / 최대(100회) |
|---|---|---|---|---|
| 1 | 옛 | 39.8 | 4.40 / 21.0 / 348.6 ms | 3.02 / 8.38 / 367.1 ms |
| 1 | 새 | 74.8 | 8.87 / 23.0 / 300.5 ms | 4.12 / 11.26 / 528.4 ms |
| 2 | 옛 | 112.6 | 4.59 / 15.7 / 228.8 ms | 3.43 / 10.31 / 302.0 ms |
| 2 | 새 | 152.5 | 10.32 / 47.6 / 381.9 ms | 5.54 / 13.33 / 716.8 ms |

읽는 법:

- **이 측정으로는 나아졌는지 말할 수 없다.** 재는 3분 동안 부하가 40 에서 166 으로 계속 올라, 새 빌드는
  두 바퀴 모두 더 바쁠 때 재졌다. 놓침은 모두 0번이었다.
- probe 자신도 터미널에서 우선순위 31 로 돌고 그 탭이 측정 경로에 들어 있다. 그래서 hanyeong 쪽
  우선순위가 오른 효과가 probe 자신이 밀리는 시간에 묻힌다.
- 실기기 확인: 새 빌드가 네 번의 설치·종료에서 모두 `준비됐습니다` 와 `전환 20번 … 탭 꺼짐 0번`, 매핑과
  단축키 되돌리기를 남겼다. `status` 는 3대 중 3대, 단축키 `[65535, 80, 0]`. 메뉴의 일시정지·다시 켜기는
  눌러 보지 못했다(화면을 다룰 수단이 없다).

## 2026-11-26 16:19: 실제 누름의 대기 기록

전환한 누름마다 키가 만들어진 시각과 탭 콜백이 불린 시각의 차이를 모은다(`hanyeong_core::lag`).
시스템(WindowServer, 앞선 탭)과 hanyeong 이 CPU 를 받기까지 기다린 시간이고, 시스템이 입력 소스를 바꾸는
시간은 들어 있지 않다. 콜백은 탭 스레드의 분포에 넣고(메인 스레드가 가져가는 중이면 다음 누름 때),
메인 스레드가 30초마다 매핑을 확인할 때 가져가 50 ms 이상인 누름이 있었으면 로그에 한 줄 남긴다. 끝날 때
실행 전체의 분포를 남긴다.

만든 시각의 단위: 합성 이벤트에서는 mach 틱이었고, 하드웨어 키는 확인하지 못했다. 나노초와 틱 두 해석
가운데 지금보다 앞이고 10초 안인 것을 고른다. 둘 다 아니면 `잴 수 없음` 으로 센다.

실기기(부하 평균 41): 새 빌드를 설치하고 `probe --mode react --count 20` 으로 합성 F19 를 20번 넣은
뒤 `launchctl kickstart -k` 로 정상 종료시켰다.

```
hanyeong: 전환 20번, 폭주 차단 0번, 탭 꺼짐 0번
hanyeong: 한영 키가 hanyeong 에 닿기까지: 20번, 50 ms 이상 0번, 가장 늦은 것 21.4 ms, 잴 수 없음 0번 (0~5 ms 17 · 5~10 ms 1 · 10~20 ms 1 · 20~50 ms 1 · 50~100 ms 0 · 100~200 ms 0 · 200~500 ms 0 · 500 ms~ 0)
```

같은 실행에서 probe 쪽 react 는 중앙값 4.23 ms, 최대 220.7 ms 였다. hanyeong 에는 20번 모두 21.4 ms 안에
닿았으므로, 그 220 ms 는 hanyeong 에 닿은 뒤(다시 보낸 누름이 probe 에 돌아가는 길이나 probe 자신)의 것이다.

확인하지 못한 것: 하드웨어 키의 만든 시각이 읽히는지(사용자가 실제로 눌러야 한다. `잴 수 없음` 이 늘면
읽히지 않는 것이다), 30초마다의 `늦게 닿았습니다` 줄(이번에 50 ms 넘은 누름이 없었다).

## 2026-11-26 17:36: 우선순위에 따른 깨어남 지연

전환이 늦는 것이 우선순위 때문인지 가르려고, 우선순위만 다른 스레드 넷을 한 프로세스에서 동시에 60초
돌렸다. 각 스레드는 5 ms 마다 `mach_wait_until` 로 잠들고, 정한 시각보다 얼마나 늦게 깨어났는지 잰다
(저장소 밖의 일회용 프로그램. 터미널 패널에서 실행). 부하 평균 109 → 145.

| 스레드 | 실제 우선순위(`ps -M`) | 깨어남 수 | 중앙값 | p99 | 최대 | 10 ms 이상 | 50 ms 이상 | 100 ms 이상 |
|---|---|---|---|---|---|---|---|---|
| 기본 | 31 | 5,322 | 3.41 ms | 51.3 ms | 192.0 ms | 796 | 56 | 10 |
| QoS user-interactive 요청 | 31 | 5,314 | 3.41 ms | 51.7 ms | 192.0 ms | 819 | 55 | 9 |
| 실시간(`THREAD_TIME_CONSTRAINT_POLICY`, 계산 0.5 ms / 제한 1 ms) | 97 | 11,963 | 0.01 ms | 0.18 ms | 0.6 ms | 0 | 0 | 0 |

- 터미널에서 띄운 프로세스는 QoS 요청이 31 로 눌렸다. hanyeong 설치본의 탭 스레드(37)와 같은 값은 재지
  못했다. 37 도 CPU 를 쓰던 46~47 의 스레드들보다 아래라 31 과 비슷할 것으로 보지만 추론이다.
- 이 부하에서 실시간이 아닌 스레드는 깨어남의 약 1% 가 50 ms 이상, 0.2% 가 100 ms 이상 늦었다. 실시간
  스레드는 최대 0.6 ms 였다.
- hanyeong 의 실제 누름 기록(16:19~16:40, 225번)에서 50 ms 이상은 1번(100.5 ms, 0.4%)이었다. 위의
  분포와 어긋나지 않는다. 그 기록은 실제 누름이 탭에 닿기까지만 잰다. 전환 한 번에는 다시 보낸 누름과
  뗌도 탭을 지나므로, hanyeong 이 CPU 를 받아야 하는 때는 세 번이다.

## 2026-11-26 18:14: 탭 스레드를 실시간 우선순위로

`hanyeong-tap` 스레드를 `THREAD_TIME_CONSTRAINT_POLICY`(주기 없음, 계산 0.5 ms, 제한 1 ms)로 바꿨다. 실패하면
QoS 37 로 남고 로그에 한 줄 남긴다. 설치본의 `ps -M` 에 `97R` 스레드가 하나 생겼고, 실패 줄은 없었다.

- 바꾸기 직전까지 돌던 37 빌드(16:40~18:13)는 실제 누름 2번, 가장 늦은 것 0.3 ms 였다. 그사이 거의 쓰지
  않아 비교할 거리가 되지 못한다.
- 실시간 빌드에 합성 F19 40번(부하 평균 46~58):

  ```
  hanyeong: 전환 40번, 폭주 차단 0번, 탭 꺼짐 0번
  hanyeong: 한영 키가 hanyeong 에 닿기까지: 40번, 50 ms 이상 0번, 가장 늦은 것 17.6 ms, 잴 수 없음 0번 (0~5 ms 33 · 5~10 ms 3 · 10~20 ms 4 · 20~50 ms 0 · …)
  ```

  probe react 는 중앙값 5.50 ms, p90 14.78 ms, 최대 256.5 ms. passthrough(200회)는 중앙값 2.87 ms,
  p90 9.80 ms, 최대 351.6 ms. 측정 뒤에도 `97R` 스레드는 그대로였다.
- **합성 키로는 효과를 가를 수 없다.** probe 의 탭은 hanyeong 보다 앞에 붙고 우선순위 31 로 돈다. 그래서
  합성 누름의 대기에는 probe 자신이 밀린 시간이 들어 있다(실시간 스레드의 깨어남 지연은 최대 0.6 ms 였다).
  효과는 probe 없이 실제로 누른 키의 기록(`늦게 닿았습니다` 줄, 종료 요약)으로 본다.

## 2026-11-26 18:27: `늦게 닿았습니다` 줄 확인

일부러 늦게 닿는 누름을 만들어 30초마다의 보고가 찍히는지 봤다. 일회용 프로그램 하나가 설치본에 `SIGSTOP`
을 보내고, F19 누름·뗌을 보내고, 약 0.3초 뒤 `SIGCONT` 를 보낸다. 이것을 두 번 했다(짝수 번 전환).

```
hanyeong: 지난 확인 뒤로 한영 키가 늦게 닿았습니다: 50 ms 이상 2번, 가장 늦은 것 431.5 ms
```

- 보고는 찍힌다. 그러니 실제 사용 중에 이 줄이 없으면 그동안 hanyeong 까지 50 ms 넘게 걸린 누름이 없던 것이다.
- 앞선 두 시도는 실패했다: 만든 시각을 200 ms 전으로 적어 보낸 키(시스템이 보낼 때 시각을 다시 적는다.
  보내기 전 `CGEventGetTimestamp` 는 0 이었다)와, 키 보내는 프로그램을 따로 띄운 것(부하 때문에 늦게 떠서
  멈추기 전이나 푼 뒤에 보냈다). 둘 다 대기 4.5~13 ms 로 잡혔다.
- 실시간 빌드에서 사용자가 실제로 누른 7번(18:14~18:21)은 가장 늦은 것이 7.7 ms 였다.

## 2026-11-27 13:50~14:37: 빠른 연타에서 전환이 안 되는 것과 보안 입력

사용자 보고: 부하가 높을 때 우측 커맨드를 빠르게 연타하면 전환이 안 될 때가 있다.

기기: 커밋 `f928b46`(0.1.3), rustc 1.100.0, 릴리스 빌드. 부하 평균 45~202(CPU 8개).

### 연타 실험(합성 F19)

저장소 밖의 일회용 프로그램이 F19 누름·뗌(누름 30 ms)을 80·100·150 ms 간격으로 11번 넣고, 3초 뒤 입력
소스를 봤다. 11은 홀수라 정상이면 시작과 달라야 한다. 같으면 홀수 개를 잃은 것이다(짝수 개 잃음은 못
본다). 바퀴마다 한 번 더 눌러 원래대로 돌려놓았다. 터미널 패널에서 실행.

| 회차 | 부하 평균(1분) | 정상 | 잃음 |
|---|---|---|---|
| 1 | 95 | 3 | 3 |
| 2 | 58 | 5 | 1 |
| 3 | 45 | 6 | 0 |
| 4 | 75 | 7 | 2 |

- 전환은 마지막 누름보다 최대 약 3초 늦게 끝났다. 한 바퀴(100 ms 간격)는 1.7초 동안 11번 누르는 내내 입력
  소스가 그대로였다가 나중에 따라왔다.
- **이 키들은 hanyeong 에 닿지 않았다.** 회차 4 를 `launchctl kickstart -k` 두 번 사이에 돌렸고, 그 사이
  hanyeong 의 종료 요약은 `전환 0번, 폭주 차단 0번, 탭 꺼짐 0번` 이었다. `probe --mode react` 로 넣은
  90번도 0번이었다. 위의 손실과 지연은 시스템 단축키(뗄 때 전환)의 것이다.

### 사용자가 실제로 누른 40번

kickstart 로 카운터를 0 으로 맞춘 뒤 사용자가 우측 커맨드를 20+20번 눌렀고, 끝난 뒤 한글 그대로였다.
hanyeong 의 종료 요약은 `전환 0번` 이었다. 탭 스레드(`97R`)는 살아 있었다.

원인: 보안 입력이 켜져 있었다. `IsSecureEventInputEnabled()` 가 참이었고, 켠 프로세스는 처음 볼 때 Slack(2217)이었다.
보안 입력이 켜져 있으면 이벤트 탭에 키가 오지 않고 시스템 단축키는 그대로 동작한다. 그래서 그동안의 전환은
모두 시스템이 했다. 켠 프로세스 번호는 볼 때마다 달랐다: 로그인 세션 사전 `kCGSSessionSecureInputPID` 가
27092(Claude), 84325(Claude), 3090(Safari), 2217(Slack) 순으로 바뀌었다. 그동안 `ioreg` 는 2217 그대로였다.
그 번호가 지금 켜 두고 있는 프로세스인지, 마지막으로 켠 프로세스인지는 확인하지 못했다.

19시간 돌던 앞선 인스턴스는 실제 누름 15번을 처리했다. 보안 입력이 늘 켜져 있던 것은 아닌 것으로 보인다(추론).

### 바꾼 것: 보안 입력을 알린다

- `hanyeong_core::secure::SecureWatch`: 상태가 바뀌었을 때만(켜짐, 켠 프로세스 바뀜, 풀림) 알릴 것을 낸다.
- `hanyeong_mac::secure`: `IsSecureEventInputEnabled`(Carbon), 세션 사전의 켠 프로세스 번호, `proc_name`.
- `status` 에 `보안 입력:` 줄이 붙는다. `run` 은 시작할 때와 30초마다 확인해 바뀌었을 때 한 줄 남긴다.
  보안 입력은 우리가 풀 수 없으므로 알리기만 한다.

릴리스 바이너리(서명 전): 537,792 → 538,048 바이트(+256). 외부 크레이트는 그대로 0개이고, Carbon 프레임워크를
링크한다.

설치본(새 빌드) 로그:

```
hanyeong: 준비됐습니다 (right-command → f19)
hanyeong: 보안 입력이 켜져 있습니다: Safari(3090). 그동안 한영 키는 hanyeong 에 닿지 않아 뗄 때 시스템이 전환하고, 기기가 바쁘면 누름을 잃습니다. 그 앱의 암호 입력란을 벗어나거나 앱을 다시 띄우면 풀립니다
```

`probe`(부하 평균 96): switch 4번 가운데 3번 측정, 1번 놓침, 중앙값 180.2 ms, 최대 369.9 ms. react 는
`4 번 모두 시간 안에 결과가 없었습니다`. 보안 입력이 켜져 있어 hanyeong 이 키를 받지 못한 것과 맞다.

확인하지 못한 것: 보안 입력이 꺼진 상태에서 hanyeong 경로로 연타하면 잃지 않는지. `보안 입력이 풀렸습니다`
줄이 찍히는지(재는 동안 계속 켜져 있었다).

## 2026-12-14 · 전역 설치와 외장 모델별 보조 키

기준은 `4033ea9`, 후보는 같은 커밋에 전역 설치와 모델별 HID 매핑을 적용한 작업 트리다.
MacBook Pro(arm64, T6000), Darwin 27.2.0, rustc 1.100.0에서
`RUSTC_WRAPPER= cargo build --release --locked -p hanyeong`으로 각각 빌드했다.
Cargo의 build-dir은 각 작업 트리 안의 `target/build-cache`로 지정했다.
이벤트 탭 콜백은 그대로 두고 연결·재확인 시에만 모델을 구분한다.
보조 키의 HID 사용 번호는 [Apple TN2450의 키 표](https://developer.apple.com/library/archive/technotes/tn2450/_index.html)를 기준으로 했다.

| 항목 | 기준 | 후보 |
|---|---|---|
| 실행 파일 크기 | 554,992 B | 572,256 B |
| 부하 평균(1분, 5분, 15분) | 14.81, 20.28, 27.41 | 220.27, 139.59, 80.18 |
| `status` 종료 코드 | 1 | 1 |
| `probe --mode passthrough --count 2` 종료 코드 | 1 | 1 |

기준 실행 결과

```text
$ ./target/release/hanyeong status
한영 키: right-command → f19
접근성 권한: 없음
보안 입력: 꺼짐
hanyeong 실행 중: 0
gksdud 실행 중: 0
입력 소스 단축키(60): 읽을 수 없거나 없음
hanyeong: 키보드 목록을 읽지 못했습니다
```

후보 실행 결과(기기 목록은 모델과 연결 정보만 발췌)

```text
$ ./target/release/hanyeong status --keyboard 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option
기본 한영 키: right-command → f19
외장 설정 미리보기: 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option
접근성 권한: 없음
보안 입력: 꺼짐
hanyeong 실행 중: 0
gksdud 실행 중: 0
입력 소스 단축키(60): 읽을 수 없거나 없음
hanyeong: HID 서비스의 매핑을 읽지 못했습니다. 연결된 기기 정보만 표시합니다.
0x8ac 0x301 Bluetooth Low Energy REALFORCE_2 Built-In 0
0x5ac 0x343 SPI Apple Internal Keyboard / Trackpad Built-In 1
```

두 빌드에서 측정 명령은 아래 오류로 끝났다.

```text
$ ./target/release/hanyeong probe --mode passthrough --count 2
hanyeong: 키 이벤트를 보내거나 받을 수 없습니다. 접근성 권한이 필요합니다(지금: 없음)
```

이 세션에서 얻은 지연 표본은 양쪽 모두 0개다. `hidutil list --matching keyboard --ndjson`으로
두 기기와 모델 ID를 확인했다. REALFORCE_2는 이 출력에서 Built-In 속성이 빠져 있다.
실제 키 입력, 분리·재연결 뒤 매핑 복구, 로그인 시 자동 실행은 확인하지 못했다.
임시 폴더의 번들은 `codesign --verify --strict --verbose=2`를 통과했다.
`plutil -lint Info.plist dev.hanyeong.plist`로 두 파일을 검사했고,
`plutil -extract ProgramArguments json -o - dev.hanyeong.plist`로 전역 경로와 모델 설정 두 개를 확인했다.

## 2026-12-14 · AppKit 키보드 설정 창

`4033ea9` 작업 트리의 앞 절 CLI 전용 빌드와 설정 창을 추가한 빌드를 각각 별도의 빈 빌드 디렉터리에서 확인했다.
MacBook Pro(arm64, Darwin 27.2.0), rustc 1.100.0, Apple clang 21.0.0.
명령은 `RUSTC_WRAPPER= CARGO_BUILD_BUILD_DIR="$PWD/target/build-cache" cargo build --release --locked -p hanyeong`이다.
두 빌드 모두 외부 크레이트 0개다. 새 빌드는 macOS의 clang과 libtool로 AppKit 창을 포함한다.

| 항목 | CLI 전용 | 설정 창 포함 |
|---|---|---|
| 깨끗한 빌드 1회 | 10.14초 | 76초 |
| `du -sk target` | 2,836 KiB | 4,096 KiB |
| 실행 파일 크기 | 572,256 B | 658,800 B |
| 상태 조회 시 부하 평균(1분, 5분, 15분) | 220.89, 188.86, 125.28 | 236.72, 193.66, 160.26 |

부하가 높고 다른 빌드와 겹친 구간이 있어 빌드 시간 차이를 설정 창의 비용으로 분리할 수 없다.
릴리스 링크에서 `___isPlatformVersionAtLeast` 기호 오류를 재현해 AppKit 활성화 메서드 지원 여부를 직접 확인하도록 수정했다.
이후 두 경로 모두 빌드가 끝났다. Intel용은 Objective-C 객체 컴파일만 확인했다.

- `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`,
  `cargo test --locked --workspace --quiet` 모두 종료 코드 0. 테스트 104개 통과, 실패와 무시 각 0개.
- [화면 검사](keyboard-settings.md)에서 모의 입력으로 단방향 변경·맞바꾸기·실패 시 초안 유지·직전 적용값 복원·모델 전환·기본값을 확인했다.
  출력은 `PASS`, 종료 코드 0. [AppKit 렌더링 결과](images/keyboard-settings.png)는 이 검사에서 생성했다.
- 별도 임시 번들의 `codesign --verify --strict --verbose=2`와 `plutil -lint Info.plist dev.hanyeong.plist` 모두 종료 코드 0.
  로그인 항목에는 전역 실행 경로와 기본 키만 남기고 두 모델의 규칙은 `keyboards.v1`에 저장되는 것을 확인했다.

변경 전후 모두 다음 명령을 사용했다. 변경 전 모델 설정 줄은 `외장 설정 미리보기`였고, 변경 후 출력은 아래와 같다.
기기 목록은 식별에 필요한 열만 발췌했다.

```text
$ ./target/release/hanyeong status --keyboard 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option
기본 한영 키: right-command → f19
키보드 설정: 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option
접근성 권한: 없음
보안 입력: 꺼짐
hanyeong 실행 중: 0
gksdud 실행 중: 0
입력 소스 단축키(60): 읽을 수 없거나 없음
hanyeong: HID 서비스의 매핑을 읽지 못했습니다. 연결된 기기 정보만 표시합니다.
0x8ac 0x301 Bluetooth Low Energy REALFORCE_2 Built-In 0
0x5ac 0x343 SPI Apple Internal Keyboard / Trackpad Built-In 1

$ ./target/release/hanyeong probe --mode passthrough --count 2
hanyeong: 키 이벤트를 보내거나 받을 수 없습니다. 접근성 권한이 필요합니다(지금: 없음)
```

두 빌드 모두 두 명령이 각각 종료 코드 1로 끝났다. 지연 표본은 각각 0개다.
설치본은 교체하지 않았다. 실제 키 입력, Caps Lock LED, 기기 재연결과 로그인 후 복원은 확인하지 못했다.

## 2026-12-14 숫자열 Fn

기준과 후보 모두 커밋 `4033ea9`에 전역 설치와 키보드 설정 창 변경이 있는 작업 트리에서 빌드했다.
후보에는 숫자열 Fn을 추가했다. Darwin 27.2.0 arm64, rustc 1.100.0, release 프로필을 사용했다.

| 검사 | 변경 전 | 변경 후 |
|---|---|---|
| `uptime` 부하 평균(1분, 5분, 15분) | 196.96, 205.31, 174.70 | 217.26, 214.25, 189.37 |
| `status` 종료 코드 | 1 | 1 |
| `probe` 종료 코드 | 1 | 1 |
| 요청한 통과 측정 수 | 2 | 2 |
| 실제 지연 표본 수 | 0 | 0 |

전후 모두 아래와 같이 나왔다. 연결 목록은 주요 열만 발췌했다.

```text
$ ./target/release/hanyeong status --keyboard 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option
기본 한영 키: right-command → f19
키보드 설정: 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option
접근성 권한: 없음
보안 입력: 꺼짐
hanyeong 실행 중: 0
gksdud 실행 중: 0
입력 소스 단축키(60): 읽을 수 없거나 없음
hanyeong: HID 서비스의 매핑을 읽지 못했습니다. 연결된 기기 정보만 표시합니다.
0x5ac 0x343 SPI Apple Internal Keyboard / Trackpad Built-In 1
0x8ac 0x301 Bluetooth Low Energy REALFORCE_2 Built-In 0

$ ./target/release/hanyeong probe --mode passthrough --count 2
hanyeong: 키 이벤트를 보내거나 받을 수 없습니다. 접근성 권한이 필요합니다(지금: 없음)
```

후보에서 다음 명령으로 설정 해석과 충돌 거부도 확인했다. 첫 명령은 같은 HID 조회 실패로 종료 코드 1,
두 번째는 설정 충돌로 종료 코드 2를 반환했다. 출력은 해당 행만 발췌했다.

```text
$ ./target/release/hanyeong status --keyboard 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option,menu=fn
키보드 설정: 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option,menu=fn
$ ./target/release/hanyeong status --keyboard 08ac:0301,menu=fn --keyboard internal,a=f20
hanyeong: --keyboard 의 값을 읽을 수 없습니다: 08ac:0301 (한영 키·예약 F 키 또는 규칙 수 확인)
```

- `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`,
  `cargo test --locked --workspace --quiet`, `cargo build --release --locked -p hanyeong` 모두 종료 코드 0.
  테스트 109개 통과, 실패 0개, 무시 0개. 릴리스 실행 파일은 675,632바이트다.
- [창 검사](keyboard-settings.md#네이티브-화면-검사)는 종료 코드 0, 출력 `PASS`. 모의 기기에서 Fn 지정·이동·복원과
  숫자열 표시 12개를 확인했다. CoreGraphics 이벤트를 메모리에서만 바꿔 F12의 키 코드 111,
  문자 U+F70F, Command·Shift와 반복 여부가 유지되는지 검사했다.
- 접근성 권한이 없어 실제 키 입력, 기기 분리 중 뗌 복구, 전환 지연을 확인하지 못했다.
  설치본, 로그인 항목과 실제 키 매핑은 변경하지 않았다.

## 2026-12-14 전역 설치 및 로그인 항목 교체

커밋 `4033ea9` 기반 작업 트리, Darwin 27.2.0 arm64, rustc 1.100.0, release 프로필.
로그인한 사용자의 터미널에서 확인한 부하 평균은 211.29, 170.07, 172.98이었다.

- 작업 셸의 `launchctl print gui/501/dev.hanyeong`은 `Could not print domain: 141: Reentrancy avoided`로 실패했다.
  로그인 세션에서 재시도했을 때 기존 앱은 종료됐지만 즉시 등록과 복구에 실패했다. 기존 로그인 항목을 별도로 다시 등록해 복구했다.
- `bootout` 후 같은 서비스가 남아 있으면 100ms 간격으로 최대 50회 확인하도록 변경했다.
  `bootstrap` 실패 시 표준 오류와 종료 상태를 표시한다. 모의 등록 상태로 해제 대기와 상한을 검사했다.
- `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`,
  `cargo test --locked --workspace --quiet`, `cargo build --release --locked -p hanyeong` 모두 종료 코드 0.
  테스트 110개 통과, 실패 0개, 무시 0개.
- 로그인 세션에서 `./target/release/hanyeong install --key right-command --target f19` 종료 코드 0.
  임시 서명으로 `/Applications/hanyeong.app`을 설치하고 기존 사용자 앱을 정리했다.
  `codesign --verify --strict --verbose=2 /Applications/hanyeong.app`과
  `plutil -lint ~/Library/LaunchAgents/dev.hanyeong.plist` 모두 성공했다.
  `launchctl print gui/501/dev.hanyeong`의 실행 경로는 `/Applications/hanyeong.app/Contents/MacOS/hanyeong`이었다.

설치 직후 손쉬운 사용 승인 전에는 로그인 항목이 재시도를 예약했고 앱 로그에 접근성 권한 안내가 남았다.
아래 상태 조회는 종료 코드 0, 터미널의 통과 측정은 종료 코드 1로 지연 표본은 0개였다.

```text
$ /Applications/hanyeong.app/Contents/MacOS/hanyeong status
기본 한영 키: right-command → f19
접근성 권한: 없음
보안 입력: 꺼짐
hanyeong 실행 중: 0
gksdud 실행 중: 0
입력 소스 단축키(60): [32, 49, 262144], 켜짐 true, 대상 F-키가 아님
키보드 0x100000ab1 Apple Internal Keyboard / Trackpad (내장 05ac:0343)
  한영 키 매핑 없음
키보드 0x1000c0bbd REALFORCE_2 (외장 08ac:0301)
  한영 키 매핑 없음
키보드 2 대 가운데 0 대에 걸려 있음
$ /Applications/hanyeong.app/Contents/MacOS/hanyeong probe --mode passthrough --count 2
hanyeong: 키 이벤트를 보내거나 받을 수 없습니다. 접근성 권한이 필요합니다(지금: 없음)
```

### 전역 앱 권한 허용 후 재확인

macOS 27.2.1(26B131)에서 시스템 설정의 `SecurityPrivacyExtension.appex`에 포함된
`Localizable.loctable`의 `ko.ACCESSIBILITY` 값은 **기기 제어 및 데이터 접근**이었다.
권한을 허용한 뒤 앱을 다시 설치하지 않고 확인했다. `launchctl print gui/501/dev.hanyeong`에서 전역 앱이
실행 중이었고, 로그에 두 키보드의 매핑과 `준비됐습니다 (right-command → f19)`가 남았다.

```text
$ /Applications/hanyeong.app/Contents/MacOS/hanyeong status
기본 한영 키: right-command → f19
접근성 권한: 없음
보안 입력: 꺼짐
hanyeong 실행 중: 1
gksdud 실행 중: 0
입력 소스 단축키(60): [65535, 80, 0], 켜짐 true, 대상 F-키로 맞춰져 있음
키보드 0x100000ab1 Apple Internal Keyboard / Trackpad (내장 05ac:0343)
  한영 키 매핑: right-command → f19
키보드 0x1000c0bbd REALFORCE_2 (외장 08ac:0301)
  한영 키 매핑: right-command → f19
키보드 2 대 가운데 2 대에 걸려 있음
```

종료 코드 0. 접근성 상태는 터미널에서 실행한 조회 프로세스의 값이다. 앱의 권한 확인은
앱 시작 로그와 실제 HID 매핑을 함께 사용했다. 터미널에 추가 권한을 부여하지 않았다.
안내 문구 수정 후 포맷, Clippy, 워크스페이스 테스트 110개가 통과했다.

## 2026-12-14 키 입력과 설정 창 병목 검토

기준은 `4033ea9`, 후보는 같은 커밋에 모델별 설정과 숫자열 Fn을 추가한 작업 트리다.
macOS 27.2.1 arm64, CPU 10코어, 메모리 32 GiB, rustc 1.100.0 환경에서 실행했다.
내장 키보드와 REALFORCE_2가 연결돼 있었다. 외장에 네 가지 규칙이 있었고 숫자열 Fn은 꺼져 있었다.
실행 중인 앱과 키 설정은 그대로 두고 별도 임시 프로그램으로 측정했다. 실제 키 이벤트는 전송하지 않았다.

### 1. 설정 창의 변경 목록 재생성

[Settings.m의 키 선택과 목록 갱신](../crates/hanyeong-mac/src/Settings.m#L297)에서
`select:` → `changeSource:` → `render` → `showChanges`가 이어진다.
선택만 바뀌어도 새 NSView와 규칙당 버튼 두 개를 만들어 스크롤 뷰에 끼우고 스크롤 위치까지 초기화한다.
규칙 64개면 클릭할 때마다 버튼 128개를 다시 만든다.

| 규칙 수 | 현재 중앙값 | 현재 p95 | 목록 갱신 생략 시 중앙값 | 생략 시 p95 |
|---:|---:|---:|---:|---:|
| 4 | 11.59 ms | 15.27 ms | 2.49 ms | 2.92 ms |
| 16 | 35.02 ms | 42.76 ms | 2.54 ms | 2.80 ms |
| 64 | 111.83 ms | 137.00 ms | 2.58 ms | 3.11 ms |

[창 검사](keyboard-settings.md#네이티브-화면-검사)와 같은 방식으로 Settings.m을 포함한 임시 AppKit 프로그램을
`xcrun clang -O2 -fobjc-arc -Wall -Wextra -Werror -framework AppKit -framework Foundation`으로 빌드했다.
선택 가능한 120개 키와 외장 키보드 예시를 사용했다. 최초 네 규칙은 PC → Mac 예시이고, 추가 규칙은 Escape로 지정했다.
전면에 띄우지 않은 창에서 Space와 Return을 번갈아 선택했다. 조건별로 6회 예열 후 61회 측정했다.
각 호출의 autoreleasepool 정리까지 포함한 벽시계 시간이다. 실제 화면에 그려지기까지의 시간은 제외했다.
비교군은 같은 창에서 초안을 고정하고 하위 클래스의 `showChanges`만 건너뛰었다. 부하 평균은
시작 16.79 / 47.09 / 108.87, 종료 21.40 / 46.65 / 107.64였다.

**우선 개선할 곳**은 단순 선택과 규칙 편집의 구분이다. 모델 또는 초안이 바뀔 때만 변경 목록을 갱신하고,
선택만 바뀌면 기존 행과 스크롤 위치를 유지한다. 실제 편집도 느리면 변경된 행만 교체한다.
위 비교군은 불필요한 작업을 분리한 실험이며 제품에 적용한 결과는 아니다.

### 2. 메인 스레드의 키보드 재조회

[주기적 재확인](../crates/hanyeong/src/app.rs#L308)에서 한 번 연 HID 서비스 목록을 사용하고,
설정 창이 보이면 [모델 목록](../crates/hanyeong-mac/src/settings.rs#L77)을 위해 새 클라이언트를 연다.
AppKit이 화면 변경 여부를 비교하기 전에 조회 비용이 든다.

| 두 기기 읽기 구간 | 중앙값 | p95 | 최대 |
|---|---:|---:|---:|
| 창이 닫혀 있을 때의 조회 경로 재현 | 3.67 ms | 16.15 ms | 29.41 ms |
| 위 구간 중 클라이언트 생성 및 서비스 목록 복사 | 2.29 ms | 7.55 ms | 7.82 ms |
| 위 구간 중 Fn 설정 확인 | 0.003 ms | 0.012 ms | 0.022 ms |
| 창이 열렸을 때의 추가 조회 경로 재현 | 3.07 ms | 10.47 ms | 22.31 ms |

로그인 세션에서 실제 [HID 읽기 함수](../crates/hanyeong-mac/src/hid.rs#L35)를 호출했다.
3회 예열 후 35 ms 간격으로 31회 측정했다. 첫 구간은 open, ID 수집, 모델·매핑 조회,
빈 복원 기록으로 recheck, Fn 설정 확인, drop까지다. 추가 구간은 새 open, 모델·이름·전송 방식 조회,
editor_rules와 drop이다. 쓰기, 보안 입력 확인, AppKit 렌더링은 제외했다.
실제 재확인은 평상시 30초 간격이며 기기 변경 뒤에는 300 ms 후부터 1초 간격으로 세 번이다.

**개선 후보**는 창이 보일 때 같은 재확인 회차에서 읽은 기기 정보를 공유하는 것이다.
재연결 감지와 적용 직전 충돌 검사를 위해 회차를 넘겨 HID 객체를 보관하거나 쓰기 직전 재검증을 제거하지 않는다.
[적용 버튼](../crates/hanyeong-mac/src/Settings.m#L431)은 메인 스레드에서
[복원 기록 동기화와 기기 쓰기·검증, 파일 저장](../crates/hanyeong-core/src/update.rs#L46)을 기다린다.
이 경로는 실제 설정을 바꾸므로 이번 측정에서 제외했다.

### 3. 키 이벤트 콜백과 측정 한계

임시 Rust 프로그램을 `rustc --edition=2024 -C opt-level=3 -C panic=abort`로 빌드했다.
기준과 후보의 [콜백](../crates/hanyeong-mac/src/tap.rs#L183)에 메모리 내 CGEvent를 직접 넘겼다.
기준 → 후보 → 후보 → 기준 순서로 실행했다. 각 조건은 100회 예열 뒤 51묶음씩 측정했다.
아래 값은 묶음별 총 시간을 반복 수로 나눈 값의 중앙값이다. 부하 평균은 16.95 / 50.23 / 112.15였다.

| 구간 | 묶음당 반복 | 기준 두 회 | 후보 두 회 |
|---|---:|---:|---:|
| 일반 키 누름 | 20,000 | 4.0 / 4.0 ns | 5.0 / 5.0 ns |
| Fn을 누르지 않은 상단 숫자 키 | 20,000 | 4.0 / 4.0 ns | 5.0 / 4.9 ns |
| 한영 누름·뗌 처리와 전송용 이벤트 생성 | 10 | 487.5 / 466.7 ns | 495.8 / 475.0 ns |
| Fn을 누른 직후 숫자 키 누름·뗌 | 2,000 | 해당 없음 | 69.4 / 68.5 ns |

같은 이벤트를 재사용했다. 한영 구간은 폭주 차단이 작동하지 않게 매번 PressGate를 새로 만들고
`CGEventPost`를 제거했다. Fn 구간은 테스트용 키 코드 복구 두 번을 포함하고, 1초 넘게 누른 뒤의
하드웨어 상태 조회는 포함하지 않는다. 시스템의 이벤트 전달, 스레드가 실행되기까지의 대기,
입력 소스 전환과 대상 앱의 표시는 어느 구간에도 포함하지 않았다.

13:32에는 10코어 CPU 유휴율이 연속 0%였고, 13:41에 `top -l 2 -n 0 -s 1`로 다시 확인했을 때는
32.50%와 39.26%였다. `ps -M -p 12425`에서 설치본의 실시간 스레드 우선순위는 97R이었다.
[기존 기록](../crates/hanyeong-mac/src/tap.rs#L237)은 한영 전환으로 판단한 누름이 탭에 도착할 때까지의
대기만 집계한다. 현재 실행 구간에 50 ms 이상 지연 경고가 없더라도 일반 키, Fn, 전송 이후의 지연은 판단할 수 없다.

**추가 진단**은 고부하에서 일반 입력과 한영 전환 직후 입력을 구분하는 것이다.
일반 키는 진단 모드에서만 일부를 표본 추출하고 키 값이나 입력 내용을 남기지 않고 대기 시간 구간별 개수만 기록한다.
한영 키는 콜백 진입과 이벤트 전송 전후를 분리해 측정한다. 설정 창에서 발견한 비용과
다른 앱에서 느껴지는 입력 지연은 스레드와 경로가 다르다.

## 2026-12-14 설정 화면과 기기 조회 개선, 비동기 저장 및 입력 지연 진단

앞 절에서 검사한 모델별 설정·숫자열 Fn 포함 버전을 기준으로 삼았다. 같은 `4033ea9` 작업 트리에서
최적화 전후를 비교했다. macOS 27.2.1 arm64, CPU 10코어, 메모리 32 GiB, rustc 1.100.0.
내장 키보드와 REALFORCE_2를 연결한 채 설치본과 사용자 설정을 유지했다.

### 키를 선택할 때의 화면 갱신

[설정 창](../crates/hanyeong-mac/src/Settings.m)에서 버튼을 재사용하고, 선택만 바뀔 때 변경 목록을 다시 만들지 않는다.
같은 AppKit 측정 프로그램을 전후 각각 `xcrun clang -O2 -fobjc-arc`로 빌드했다. 숨긴 창에서 Space와 Return을
번갈아 선택했다. 6회 예열 후 61회 측정했다. 목록을 생략하지 않은 조건이며 단위는 ms다. 측정 직후 부하 평균은 33.21 / 40.75 / 77.36이었다.

| 규칙 수 | 이전 중앙값 | 이후 중앙값 | 이전 p95 | 이후 p95 |
|---:|---:|---:|---:|---:|
| 4 | 9.718 | 2.044 | 11.855 | 2.178 |
| 16 | 27.548 | 2.037 | 30.274 | 2.160 |
| 64 | 101.636 | 2.049 | 125.387 | 2.188 |

64개에서 목록 갱신을 강제로 생략한 대조군은 개선 후 중앙값 2.054 ms였다.
선택 처리 함수가 반환될 때까지 측정했다. 화면에 실제 픽셀이 표시되는 시점은 측정하지 않았다.

### 열린 창의 기기 정보 갱신

[HID 목록](../crates/hanyeong-mac/src/hid.rs)을 한 회차에 한 번 열고 매핑 확인과 창 갱신에 함께 사용한다.
기본 정보는 그 회차에만 보관하고 매핑 값은 다시 읽는다. Fn 규칙이 없어 Fn 신호 검사는 생략됐다.
기기 두 대, 외장 규칙 네 개, 35 ms 간격, 예열 3회 후 각 31회, 읽기 전용으로 측정했다.
13:53 부하 평균은 23.65 / 37.42 / 74.46이었다.

| 창 갱신을 위해 추가된 구간 | 중앙값 | p95 |
|---|---:|---:|
| 이전 · 별도 목록 열기, 표시 정보 구성과 해제 | 3.2510 ms | 8.4415 ms |
| 이후 · 공유 목록에서 표시 정보 구성과 최종 해제 | 0.5192 ms | 2.5269 ms |

개선 후 열린 창 기준으로 매핑 확인과 목록 수명 전체를 포함한 중앙값은 4.3902 ms였다.
이전에는 첫 목록을 이미 해제한 뒤 창을 위해 새 목록을 만들었다. 개선 후에는 공유 목록의 해제까지 추가 구간에 포함했다.
화면 렌더링과 기기 쓰기는 제외했다.

### 입력 지연 진단 비용

[진단](../crates/hanyeong-mac/src/tap.rs)은 기본으로 꺼져 있다. 일반 키는 첫 누름부터 16회마다 한 번,
한영 전환은 신호를 생성하고 전송할 때마다 측정한다. 콜백은 통계 전달 중 잠금을 기다리지 않는다.
[메뉴와 사용법](../README.md#입력이-밀릴-때)에 따라 실행 중 켜거나 끌 수 있다.

앞 절과 같은 메모리 내 콜백 측정을 이전 → 진단 끔 → 진단 켬 순서로 실행하고 역순으로 반복했다.
`rustc --edition=2024 -C opt-level=3 -C panic=abort`로 빌드했고 각 조건에서 100회 예열 후 51묶음을 측정했다.
표는 묶음당 시간을 반복 수로 나눈 값의 중앙값 두 회분이며 단위는 ns다.

| 구간 | 묶음당 반복 | 이전 | 이후 진단 끔 | 이후 진단 켬 |
|---|---:|---:|---:|---:|
| 일반 키 누름 | 20,000 | 5.0 / 5.0 | 5.3 / 5.3 | 8.3 / 8.3 |
| Fn 없이 상단 숫자 키 누름 | 20,000 | 5.0 / 4.9 | 5.0 / 4.9 | 7.4 / 7.4 |
| 한영 누름·뗌과 전송용 이벤트 생성 | 10 | 479.2 / 466.7 | 466.7 / 466.7 | 500.0 / 495.8 |
| Fn과 숫자 키 누름·뗌 | 2,000 | 69.4 / 69.4 | 69.2 / 68.9 | 68.4 / 68.7 |

동일 이벤트를 재사용했고 `CGEventPost`는 측정 프로그램에서 제거했다. Fn 구간에는 키 코드 복구 두 번이 포함된다.
이 비용에는 실제 시스템 전송, 스레드 대기, 입력 소스 전환이나 화면 표시가 포함되지 않는다.

### 저장과 검증

[적용 처리](../crates/hanyeong/src/app.rs)는 별도 스레드에서 HID 쓰기와 검증, 복원 기록과 설정 파일 저장을 수행한다.
메인 큐에서 결과를 확정하며 종료 요청이 먼저 들어오면 저장이 끝날 때까지 기다렸다가 매핑을 복원한다.
모의 저장으로 중복 적용 차단, 미연결 모델 저장, 실패 후 복원 기록 유지와 재시도를 확인했다.
임시 테스트에서 작업 스레드의 완료 알림이 메인 런 루프에서 한 번 처리됐다.
실제 사용자 매핑 쓰기와 파일 저장의 소요 시간은 측정하지 않았다.

- `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `git diff --check` 통과
- `cargo test --locked --workspace --quiet` 117개 통과, 실패 및 무시 0개
- `cargo build --release --locked -p hanyeong` 통과, 실행 파일 675,856 → 676,608바이트
- [네이티브 화면 검사](keyboard-settings.md#네이티브-화면-검사) 통과, x86_64 macOS 10.12 대상 Clang 구문 검사 통과. 생성한 PNG는 README 그림과 동일했다.

### 로그인 세션의 상태와 통과 모드 측정

변경 전후에 같은 세션에서 아래 명령을 실행했다. 두 번 모두 상태 확인은 성공했다. 터미널의 접근성 권한이 없어
통과 모드 측정은 두 번 다 실패했다. 유효 표본은 각각 0개로 실제 입력 지연의 개선 여부는 판단할 수 없다.
설치된 앱은 기존 빌드로 계속 실행 중이었다. 아래는 두 시점의 시간과 부하, 공통 출력이다.

```sh
date
uptime
./target/release/hanyeong status
echo status=$?
./target/release/hanyeong probe --mode passthrough --count 2
echo probe=$?
```

```text
2026년 12월 14일 월요일 13시 48분 01초 KST
13:48  up 6 days, 16:24, 21 users, load averages: 35.81 38.01 90.04
2026년 12월 14일 월요일 13시 55분 05초 KST
13:55  up 6 days, 16:31, 17 users, load averages: 20.60 31.34 67.52

기본 한영 키: right-command → f19
키보드 설정: 08ac:0301,left-alt=left-win,left-win=left-alt,right-alt=hangul,right-win=right-alt
접근성 권한: 없음
보안 입력: 꺼짐
hanyeong 실행 중: 1
gksdud 실행 중: 0
입력 소스 단축키(60): [65535, 80, 0], 켜짐 true, 대상 F-키로 맞춰져 있음
키보드 0x100000ab1 Apple Internal Keyboard / Trackpad (내장 05ac:0343)
  한영 키 매핑: right-command → f19
  요청한 매핑과 일치
키보드 0x1000c0bbd REALFORCE_2 (외장 08ac:0301)
  한영 키 매핑: right-alt → f19
  left-alt → left-win
  left-win → left-alt
  right-win → right-alt
  요청한 매핑과 일치
키보드 2 대 가운데 2 대에 걸려 있음
status=0
hanyeong: 키 이벤트를 보내거나 받을 수 없습니다. 접근성 권한이 필요합니다(지금: 없음)
probe=1
```

## 2026-12-14 세션 탭에서 F19를 직접 전달하는 실험

`4033ea9` 작업 트리, macOS 27.2.1 arm64, 10코어, 32 GiB. 설치본은 일시정지하고 매핑과 단축키 60번은 유지했다.
[독립 실험 앱](../tools/switch_lab.m)에서만 합성한 F19를 받아 두 전송 경로를 비교했다.
A는 `CGEventPost(kCGHIDEventTap, …)`, B는 `CGEventTapPostEvent(proxy, …)`다.
입력 소스는 ABC와 두벌식 두 개였다. 일시정지, 실험 창 포커스, 권한, F19 설정을 확인하고 실행했다.

### 1차 · 전송 경로 검증

14:08:16~14:08:51 KST, 부하 평균 47.46 / 32.86 / 45.54 → 54.12 / 36.30 / 46.29.
처음 두 시도는 일시정지 확인과 창 포커스 확인에서 각각 중단돼 키를 보내지 않았다. 이후 실험 창을 앞으로 가져왔다.
두벌식에서 전환 없이 `ㄱ → 가` 입력을 확인하고, 전환만 네 번 수행해 두 경로의 왕복 동작을 확인했다.
본 비교는 A–B–B–A 순서로 각 구간에 0·2·5·10·20·40 ms 목표 간격과 두 방향을 한 번씩 배치했다.
짝수 번째 구간에서는 간격을 역순으로 적용했다. 각 전환을 550 ms 관찰했고 시작 언어로 복귀했다.

| 지표 | A · HID 재전송 | B · 같은 탭 뒤로 전달 |
|---|---:|---:|
| 목표 소스 확인 및 유지 | 24/24 | 24/24 |
| 보낸 이벤트가 실험 탭을 다시 거친 횟수 | 48 | 0 |
| 콜백 진입 후 이벤트 두 개 생성 및 전송 반환 중앙값 / p95 | 17 / 425 µs | 2 / 6 µs |
| 창에서 목표 소스 ID 관측 중앙값 / p95 | 25.849 / 38.668 ms | 25.521 / 33.302 ms |
| 한 시행 내 가장 긴 소스 조회 간격의 중앙값 | 16.264 ms | 15.449 ms |

p95는 정렬 후 누적 95%에 처음 도달하는 관측값을 썼다. 창의 이벤트 처리와 소스 조회가 같은 스레드에서
실행돼 실제 글자 전송도 늦어졌다. 영문으로 바뀐 뒤에는 정상 `rk` 결과가 두 방식 모두 0/12였으며,
안정된 ABC에서의 대조 입력이 없어 전환 실패로 해석할 수 없다. 이 회차의 문자 결과는 채택 판단에서 제외했다.

### 2차 · 별도 프로세스에서 입력 소스 확인

14:14:12~14:14:42 KST, 부하 평균 51.24 / 54.23 / 51.74 → 42.60 / 51.79 / 50.94.
실험 창에서 글자를 처리할 때 관측이 밀리는 영향을 분리하려고 독립된 명령행 프로세스에서도
`TISCopyCurrentKeyboardInputSource`를 조회했다. 전환 요청 시각과 관찰자는 같은 단조 시계를 사용했다.
합성 R·K는 별도 작업 큐에서 실험 창 PID로만 보냈다. A–B–B–A 순서와 시행당 550 ms 관찰을 유지했다.

재빌드 직후 권한이 해제돼 `AX=0 post=0`인 시도에서는 키를 전송하지 않았다. 실험 앱의 권한을 다시 켠 뒤
`AX=1 post=1 sources=1 F19=1 paused=1 secure=0`을 확인했다. 영문 키에 유니코드 값을 지정했더니
두벌식에서 전환 없이도 `ㄱ → 가` 대조 입력이 실패했다. 대조 검사는 `DONE completed=0 restored=1`로 종료했다.
이후 소스 변경 시점만 조사하는 48회를 별도로 실행했다. 이 회차에서 실제 사용자가 첫 글자를 잘못 입력할 확률은 추정할 수 없다.

| 2차 측정 | A · HID 재전송 | B · 같은 탭 뒤로 전달 |
|---|---:|---:|
| 창과 독립 관찰자 양쪽에서 확인한 전환 | 24/24 | 24/24 |
| 보낸 이벤트가 실험 탭을 다시 거친 횟수 | 48 | 0 |
| 이벤트 쌍 생성·전송 반환 중앙값 / p95 | 17.5 / 274 µs | 3.5 / 7 µs |
| 창에서 목표 ID 관측 중앙값 / p95 | 25.093 / 35.703 ms | 24.693 / 32.271 ms |
| 독립 관찰자에서 목표 ID 관측 중앙값 / p95 | 18.430 / 34.385 ms | 20.558 / 37.247 ms |
| 독립 관찰자, 두벌식 → ABC 중앙값 (각 12회) | 19.271 ms | 18.177 ms |
| 독립 관찰자, ABC → 두벌식 중앙값 (각 12회) | 18.019 ms | 21.942 ms |
| 독립 관찰자의 변경 직전·직후 조회 간격 중앙값 / p95 | 5.139 / 20.161 ms | 4.693 / 19.378 ms |

독립 관찰 결과는 초기 상태 1건과 변경 48건이었다. 각 시행 550 ms 안에 목표 언어를 한 번씩 관측했다.
실험 창과 독립 관찰자 사이에 어느 쪽이 빠른지 순위가 바뀌었다. 관측값은 소스 상태 전파와 조회 지연을
포함한다. 독립 관측 중앙값의 차이 2.13 ms보다 변경 직전·직후 조회 간격의 중앙값이 컸다.
작은 표본에서 기존 방식과 후보의 체감 속도 우열을 가리기 어렵다. 전달 경로 단축만 확인하고 기본 동작은 유지한다.

[빌드와 재현 방법](switch-latency.md#재현-방법)에서 다음 명령을 사용한다. 실행 스크립트는 실험 때 사용한
`open -n -W --stdout … --args --compare` 및 독립 관찰 실행을 한데 묶었다. 대조 시험은 `compare`,
시간 측정만 재현할 때는 `timing`을 쓴다. 설치된 앱을 일시정지하고 실험 앱에만 권한이 있는 상태에서 실행한다.

```sh
sh tools/build_switch_lab.sh
sh tools/run_switch_lab.sh check
sh tools/run_switch_lab.sh timing
```

`xcrun clang -O2 -Wall -Wextra -Werror` 빌드, 실험 앱 서명 검증, 두 셸 스크립트 구문 검사와
`git diff --check`가 종료 코드 0이었다. 2차 측정은 `DONE completed=1 restored=1`로 끝나 두벌식으로 돌아왔다.
14:15에 설치본의 세션 탭이 다시 활성화됐고 `./target/release/hanyeong status`가 종료 코드 0,
내장·외장 2/2대 매핑 일치를 보고했다. Rust 제품 코드와 설치본은 바꾸지 않았다.

다음 실험에서는 전환 없이 양쪽 언어에서 글자 조합이 정상인 입력 경로부터 확보한다. PID 지정 합성 문자를
정답으로 사용하지 않고, 실제 키보드로 전용 입력란에 입력한 고정 패턴의 첫 조합과 최종 결과를 확인한다.

## 2026-12-14 TIS 직접 전환 실험

[실험 앱](../tools/tis_lab.m)에서 ABC와 두벌식을 `TISSelectInputSource`로 직접 선택했다.
설치된 한영은 평소처럼 실행한 채 이벤트 탭과 키 매핑을 변경하지 않았다.
macOS 27.2.1 arm64, 10코어, 메모리 32 GiB, Apple Clang 21.0.0, `4033ea9` 작업 트리에서 실행했다.

**결론은 현재 F19 경로 유지다.** 백그라운드 직접 선택 API는 중앙값 3.39 ms 만에 반환했지만
별도 프로세스가 목표 입력 소스를 관측한 시점은 요청 후 중앙값 20.36 ms였다. 앞 실험의 기존 F19 경로는
18.43 ms였다. 시스템 부하와 시험 조건이 달라 이 차이를 전환 방식의 차이로 확정할 수 없다.

### 측정 방법

- D는 실험 창이 파이프로 요청을 보내면 별도 백그라운드 프로세스가 메인 스레드에서
  현재 소스와 포커스를 확인한 뒤 직접 전환한다. 메뉴바 앱과 타이핑하는 앱이 서로 다른 상황을 모사했다.
  F는 글자를 받는 창이 자기 메인 스레드에서 직접 전환한다. 보통의 한영이 다른 앱에 그대로 적용할 수 있는 조건은 D 쪽이다.
- 시작 전에 활성 소스 두 개를 확인하고 참조를 준비했다. 앱 실행과 최초 TIS 초기화 시간은 제외했다.
  D의 요청 시작은 파이프에 쓰기 직전, F는 직접 호출 직전이다. 두 경로 모두 물리 키 전달이나 이벤트 탭 대기 시간은 포함하지 않는다.
- 창에서 현재 소스 ID와 AppKit 입력 컨텍스트의 선택 ID를 확인했다. [독립 관찰자](../tools/switch_observer.c)는
  별도 프로세스에서 현재 소스 ID를 읽었다. 같은 단조 시계로 각 시행의 시작 후 550 ms 동안 변화를 관찰했다.
  네 구간을 D–F–F–D 순으로 진행했다. 각 구간에 12회씩, 각 경로에 두벌식 → ABC와 ABC → 두벌식이 각각 12회다.
- 14:20:57~14:21:26 KST, 부하 평균 125.19 / 67.96 / 55.11 → 142.71 / 77.52 / 59.01.
  앞서 F19 두 경로를 비교할 때의 1분 부하 평균은 51.24 → 42.60이었다. 당시에는 실험 창에 합성 문자도 전달했다.
  이번 시간 측정에서는 문자 입력을 제외했다.

### 본 측정 48회

단위는 ms이며 각 칸은 중앙값 / p95 / 최댓값이다. p95는 오름차순 24개 중 23번째 값이다.

| 구간 | D · 백그라운드 요청 | F · 입력창 직접 요청 |
|---|---:|---:|
| 요청 시작 → API 호출 진입 | 0.98 / 1.99 / 2.60 | <0.01 / <0.01 / <0.01 |
| API 호출 자체 | 3.39 / 12.27 / 16.38 | 12.65 / 18.55 / 28.69 |
| 요청 시작 → 실험 창에서 목표 ID 관측 | 17.14 / 154.32 / 248.40 | 12.65 / 18.56 / 28.69 |
| 요청 시작 → AppKit 입력 컨텍스트 ID 관측 | 17.14 / 154.33 / 248.40 | 12.65 / 18.56 / 28.70 |
| 요청 시작 → 독립 관찰자에서 목표 ID 관측 | 20.36 / 34.19 / 43.70 | 18.88 / 24.69 / 29.75 |
| 독립 관찰자의 변경 직전·직후 조회 간격 | 8.58 / 24.16 / 38.78 | 7.30 / 16.49 / 16.80 |

모든 시행에서 반환 코드가 0이었고 호출 프로세스의 즉시 조회 결과가 목표 소스와 일치했다.
실험 창과 독립 관찰자 모두 두 조건에서 각각 24/24회 목표를 확인했고, 관측 구간 중 원복은 0회였다.
독립 관찰자가 확인한 방향별 중앙값은 두벌식 → ABC에서 D 20.22 ms, F 19.62 ms,
ABC → 두벌식에서 D 22.49 ms, F 13.37 ms였다.

가장 늦은 D 시행에서 API 호출 자체는 2.03 ms, 독립 관측은 요청 후 8.21 ms, 창의 관측은 248.40 ms였다.
이때 창의 조회 간격은 최대 246.15 ms였다. 두 번째로 늦은 시행도 독립 관측 14.37 ms,
창의 관측 154.32 ms, 최대 조회 간격 150.60 ms였다. 창이 해당 구간에 언제 입력 가능한 상태가 됐는지는 알 수 없다.
실험 앱의 표준 오류에는 `error messaging the mach port for IMKCFRunLoopWakeUpReliable`가 한 번 나타났다.
개별 지연과의 인과관계는 확인하지 못했다.

### 대조 시험과 재현

예비 전환 4회 모두 성공하고 시작 언어로 돌아왔다. 전환 전 고정된 상태에서 창에만 AppKit 시험 이벤트 R·K를
전달했을 때 ABC는 두 번 모두 정상, 두벌식은 첫 조합과 최종 글자 모두 불일치했다.
따라서 이 시험으로 첫 글자의 정확도나 화면 표시 지연을 판단하지 않는다.
첫 시간 측정은 F 구간 동안 백그라운드 프로세스의 대기 제한 3초가 지나 36회 뒤 종료했다.
`DONE completed=0 restored=1`로 종료 코드 1을 확인했고 분석에서도 제외했다.
대기 제한을 30초로 변경한 뒤 전체 순서를 처음부터 측정했다.

```sh
sh tools/build_tis_lab.sh
sh tools/run_tis_lab.sh smoke
sh tools/run_tis_lab.sh timing
```

위 두 실행 명령은 실제 입력 소스를 각각 4회, 48회 바꾼다. ABC와 두벌식만 활성화된 로그인 세션에서
실험 창의 포커스를 유지한다. 별도 접근성 권한과 한영 일시정지는 필요 없다. 빌드에는
`xcrun clang -O2 -Wall -Wextra -Werror`와 실험 앱의 임시 서명을 사용했다.
빌드 및 검증, 예비 시험, 수정 후 시간 측정은 종료 코드 0이었다. 본 측정은 `DONE completed=1 restored=1 controls=-1`로
두벌식에 복귀했다. `controls=-1`은 이 회차에 문자를 보내지 않았다는 뜻이다. 실행 스크립트에는 측정 후 요약을 추가했다.
14:21:45에 `./target/release/hanyeong status` 종료 코드 0, 실행 프로세스 1개, 두 키보드 모두 매핑 일치,
세션 탭 활성 상태를 확인했다.

[시행별 결과](measurements/tis-2026-12-14/timing.csv)와 [독립 관찰 기록](measurements/tis-2026-12-14/timing.csv.times)은
두 파일에서 같은 기준 시각을 빼 상대 나노초로 보관했다. 아래 명령은 입력 소스를 건드리지 않고 동일한 수치를 다시 계산한다.

```sh
python3 tools/tis_report.py docs/measurements/tis-2026-12-14/timing.csv
```

## 2026-12-14 실물 키보드 첫 글자 확인

macOS 27.2.1 arm64, Apple Clang 21.0.0, `4033ea9` 작업 트리, 14:32 KST.
설치된 한영의 기존 전환 방식을 유지했다. 사용자 본인이 전용 AppKit 창에서 한영 키와 R·K 위치를 눌렀다.
[측정 앱](../tools/typing_lab.m)은 자기 창에서만 이벤트를 받아 처리한다. 전역 이벤트 탭을 추가하지 않았으며
입력 소스를 직접 바꾸지 않았다. 입력 문자열과 키별 시각은 파일에 저장하지 않았다.

| 조건 | 목표 소스 | 첫 입력 | 최종 입력 |
|---|---:|---:|---:|
| 준비 · 두벌식 → ABC → 두벌식 순서로 안정된 상태에서 입력 | 3/3 | 3/3 | 3/3 |
| 본 측정 · 두벌식 → ABC | 4/4 | r 4/4 | rk 4/4 |
| 본 측정 · ABC → 두벌식 | 4/4 | ㄱ 4/4 | 가 4/4 |

첫 입력은 R 처리 중 나타난 첫 조합 또는 삽입 결과를 검사했다. K까지 처리하고 약 450 ms 후
입력란의 전체 문자열을 확인했다. 한글은 조합 중인 문자도 포함한다. Enter로 확정한 뒤의 검사는 별도다.
본 측정 8회 모두 창에서 목표 입력 소스 ID를 먼저 관측하고 그 뒤 R의 키 누름 이벤트를 처리했다.
창이 이벤트를 받은 순서로 실제 키를 누른 간격을 추정할 수 없다. 시스템이 F19를 먼저 소비해
실험 창은 전환 키의 물리적 누름 시각을 받지 못한다. 0~5 ms 간격의 성공률과 다른 앱에서의 동작은 미확인이다.
키보드 모델별로 구분하지 않았다. 실험 중 별도 부하 표본은 얻지 않았다. 14:33:50의 사후 부하 평균은 25.07 / 52.61 / 58.53이었다.

창이 뜰 때 표준 오류에 `error messaging the mach port for IMKCFRunLoopWakeUpReliable`가 한 번 남았다.
대조와 본 측정은 정상 종료했고 시작 언어 두벌식으로 돌아왔다. 출력의 마지막 줄은 다음과 같다.

```text
DONE controls=3 trials=8 correct=8 sameSource=1 reason=8회 중 8회 일치
```

### 재현

ABC와 두벌식을 사용하는 환경에서 한영을 평소처럼 켜 둔다. Shift와 Caps Lock을 끄고 창의 안내를 따른다.
처음에는 한영 키 없이 R과 K를 누른다. 다음 두 번은 한영 키를 한 번 눌러 안내가 바뀐 뒤 R·K를 누른다.
그다음 여덟 번은 한영 키를 누르고 곧바로 R·K를 입력한다. 매회 다음 안내가 자동으로 나타난다.
총 10번 전환한다. Esc로 중단하면 그 시점의 입력 언어를 유지한다.

```sh
sh tools/build_typing_lab.sh
work=$(mktemp -d)
open -n -W --stdout "$work/result" "$PWD/target/Hanyeong Typing Lab.app"
cat "$work/result"
```

`xcrun clang -Wall -Wextra -Werror -fobjc-arc -O2`, 임시 앱 서명 검사와
`--test`의 문자 판정 및 순서 검사가 종료 코드 0이었다. 실측 뒤 중복 입력기 조회를 하나로 줄이고
같은 검사들을 다시 통과했다. 실물 입력은 변경 전 한 세트만 수집했다.

### 자체 입력기의 조합 처리 가능성

[로컬 검사](../tools/composition_smoke.m)는 별도 입력기 설치 없이 두 개의 숨겨진 NSTextView에
고정 조합 예시를 전달했다. 조합 범위 갱신, 완성된 글자와 자음만 있을 때의 전환, 선택 영역 교체,
빈 상태에서의 연속 전환, 중복 확정 방지, 두 세션의 상태 분리를 검사했다.

```sh
xcrun clang -Wall -Wextra -Werror -O2 -fobjc-arc -framework AppKit tools/composition_smoke.m -o target/composition-smoke
./target/composition-smoke
```

종료 코드 0, `PASS 11 AppKit text and marked-range checks`. 고정된 ㄱ과 가를 사용한 입력란 검사다.
조합 엔진, IMKServer와 실제 클라이언트 사이의 통신, 키 전달과 처리 지연은 포함하지 않는다.
[설계 검토](switch-latency.md#자체-입력기에서-전환을-처리한다면)에 후속 조건을 정리했다.

## 2026-12-14 두벌식 조합 실험 앱

[Hanyeong Composer](../experiments/ime/README.md)를 별도 실험 앱으로 빌드했다.
`4033ea9` 작업 트리, macOS 27.2.1 arm64, 10코어, 32 GiB, Apple Clang 21.0.0, `-O2`.
14:49:48 KST 부하 평균은 16.10 / 28.19 / 38.00이었다. 제품 코드, 설치본, F19 시스템 단축키와 HID 매핑은 유지했다.

### 검증 결과

```sh
sh experiments/ime/build.sh
sh experiments/ime/verify.sh
xcrun clang -std=c11 -Wall -Wextra -Werror -O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer \
  experiments/ime/dubeol.c experiments/ime/test_dubeol.c -o target/dubeol-sanitize
target/dubeol-sanitize
```

최종 빌드, 서명 확인, 로그인 세션의 검사와 AddressSanitizer·UndefinedBehaviorSanitizer 검사는 각각 종료 코드 0이었다.
`--test`에서 서로 다른 두 세션의 문자열과 조합 범위를 17회 확인했다. `--view-test`는 창의 이벤트 처리로
Shift + Space → R K → Shift + Space → R K를 전달해 가rk와 조합 종료를 확인했다.
C 조합기는 현대 한글 11,172자를 키 입력으로 구성하고 각 음절을 빈 상태까지 지웠다. 임의의 긴 문장이나
모든 편집 동작을 완전 탐색한 것은 아니다.

### 같은 프로세스의 숨긴 창에서 측정한 시간

미리 만든 키 이벤트를 재사용하고 Shift + Space를 창에 전달하기 직전부터 R 이벤트 처리가 반환될 때까지
`CLOCK_UPTIME_RAW`로 측정했다. K를 보내 후속 조합과 최종 문자열을 확인하는 시간은 제외했다.
두 방향을 한 쌍으로 20회 예열 후 200쌍 측정했다. p95는 정렬한 200개 중 190번째 값이다.
예열 포함 각 방향에서 R과 K 직후의 문자열과 조합 상태를 각각 확인해 총 880회 통과했다.

| 동작 | 표본 | 중앙값 | p95 | 최대 |
|---|---:|---:|---:|---:|
| 빈 입력란에서 한글로 전환하고 ㄱ 조합 시작 | 200 | 207.292 µs | 304.166 µs | 522.708 µs |
| 가를 확정하고 영문으로 전환해 r 삽입 | 200 | 368.312 µs | 511.208 µs | 756.125 µs |

두 번째 방향에는 기존 글자를 확정하는 작업이 포함된다. 창에 직접 이벤트를 전달하므로 하드웨어 키 입력,
WindowServer, 다른 앱과의 입력기 통신, 픽셀 표시까지의 시간은 포함하지 않는다.
기존 F19·TIS 실험은 다른 프로세스에서 입력 소스 ID가 바뀔 때까지 측정했으므로 속도 배수를 계산할 수 없다.

### InputMethodKit 경계

- 일반 셸의 AppKit 검사는 종료 코드 134로 중단돼 로그인 세션에서 다시 확인했다.
- 초기 `initWithName:controllerClass:delegateClass:` 경로는 로그인 세션에서 종료 코드 139로 중단됐다.
  충돌 기록은 IMK 서버의 초기화 메서드를 가리켰다. [번들 기반 초기화](https://developer.apple.com/documentation/inputmethodkit/imkserver/init%28name%3Abundleidentifier%3A%29?language=objc)로 변경하니 서버가 생성됐다.
- 로컬 입력란을 IMK 컨트롤러에 직접 전달하는 시도는 `NSInvalidArgumentException: unexpected client proxy of class HYLabClient`로
  종료 코드 3이었다. 공개 IMKTextInput 메서드를 구현해도 동일했다. 이 경로는 제거했다.
  최종 `--server-test`는 서버 초기화와 번들 ID만 검증한다. 실제 클라이언트 연결 실패를 통과로 집계하지 않았다.
- 현재 앱에서는 창이 키를 받아 조합기를 직접 호출한다. 다른 앱에서 Shift + Space가 IMK까지 도착하는지,
  보안 입력과 포커스 이동에서 조합이 유지되는지, 전환 후 첫 글자가 정확한지는 별도 검증이 필요하다.

### 2026-12-14 입력 소스 목록 아이콘 크기 검사

기준 `4033ea9`의 작업 트리, macOS 27.2.1 arm64, Apple clang 21.0.0, 실험용 IMK 빌드(-O2), 부하 평균 30.02 / 47.87 / 46.00. 별도 임시 디렉터리에서 실험 앱과 자산을 복사해 검사했다. 전환 동작과 키 매핑은 변경하지 않았다.

- 이전 설치본에서 AppKit이 읽은 `Lab.png`는 256×256픽셀, 256×256포인트였다. 같은 원본 PNG와 이전 아이콘 키를 가진 재현 번들에서 `target/hy-lab-verify-icon "$T/Old.app"`는 종료 1로 이 문제를 검출했다.
- `sh experiments/ime/system/build.sh` 종료 0. 빌드 시 `tsInputMethodIconFileKey`가 가리키는 파일과 @2x 파일을 NSImage로 읽는다. `LabMenu.png` 16×16픽셀과 `LabMenu@2x.png` 32×32픽셀이 모두 16×16포인트였다. 별도로 설치된 앱에도 `target/hy-lab-verify-icon "$HOME/Library/Input Methods/Hanyeong Lab.app"`와 `codesign --verify --strict "$HOME/Library/Input Methods/Hanyeong Lab.app"`를 실행해 각각 종료 0을 확인했다.
- 로그인 세션에서 `target/hy-lab-source status` 종료 0. 등록된 입력 소스의 아이콘 URL을 조회한 결과 `menu=LabMenu.png size=16.0x16.0pt`였다. 기존 입력 메뉴와 설정 창에는 이전 크기가 남았다. 입력 메뉴 프로세스가 다시 시작된 뒤 메뉴에서, 시스템 설정 앱을 다시 연 뒤 키보드 설정 목록에서 사용자가 정상 크기를 확인했다.

## 2026-12-14 Safari와 Rex에서 시스템 입력기 확인

기준 `4033ea9`의 작업 트리, macOS 27.2.1 arm64, Apple clang 21.0.0, `-O2`.
등록 전 14:58 부하 평균은 71.87 / 54.12 / 45.55, 종료 시점 15:05에는 23.17 / 34.28 / 40.44였다.
두 앱의 시험 시점과 시스템 부하가 다르다. [재현 절차](../experiments/ime/README.md#safari와-rex에서-시험하기)에 따라
기존 F19 설정을 유지한 채 Hanyeong Lab을 선택했다. 클라이언트별 조합기를 두고, 시스템 입력 세션에서는
클라이언트가 현재 조합 범위를 교체하도록 `NSNotFound`를 사용했다.

실물 키로 Shift + Space → R K → Shift + Space → R K를 눌렀다.
Safari의 [로컬 입력란](../experiments/ime/system/test.html)에서 사용자가 `가rk` 일치를 확인했다.
Rex 첫 탭은 입력 없이 180초 뒤 종료됐다. 재시험에서 [한 줄 검사](../experiments/ime/system/terminal.py)가
Enter까지 받은 결과는 `match`였다. 두 앱 모두 조합 중인 가가 한 번 확정되고 영문 rk가 이어졌다.

| 클라이언트 분류 | 기록 순번 | 전환 처리 (ms) | 다음 알파벳 처리 (ms) |
|---|---:|---:|---:|
| Safari·WebKit | 1 | 0.004667 | 2.279125 |
| Safari·WebKit | 2 | 1.419791 | 1.266375 |
| Safari·WebKit | 3 | 0.001500 | 1.203333 |
| Safari·WebKit | 4 | 2.190458 | 0.670208 |
| Rex | 1 | 0.004958 | 1.641500 |
| Rex | 2 | 2.865292 | 1.195041 |

`CLOCK_UPTIME_RAW`로 [컨트롤러](../experiments/ime/Controller.m) 내부에서 조합기 호출 전후를 각각 측정했다.
전환에 조합 확정이 필요하면 해당 호출 비용도 포함된다. [비동기 기록](../experiments/ime/system/metrics.h)에
키와 문자열, 방향, 창 정보가 없어 각 쌍을 특정 문자나 성공 횟수로 집계할 수 없다.
물리 입력부터 콜백 도착까지, 두 키 사이의 간격과 화면 표시까지의 시간은 제외된다.
표본이 적어 앱별 성능 순위나 기존 방식 대비 개선율은 계산하지 않았다.

두벌식 복귀 후 `hy-lab-source disable`과 `status`로 `registered=1 enabled=0 running=0`을 확인했다.
내장 키보드와 REALFORCE_2의 매핑도 기존 설정과 일치했다. 보안 입력, 조합 중 앱 이동, 연속 전환은 검증하지 않았다.

## 2026-12-14 같은 입력란에서 F19와 자체 입력기 비교

`4033ea9` 작업 트리, macOS 27.2.1 arm64, Apple clang 21.0.0, `-O2`.
[Hanyeong Typing Lab](../tools/typing_lab.m)의 같은 AppKit 입력란에서 사용자가 전환 키 → R → K를 직접 눌렀다.
기존 한영과 Hanyeong Lab을 차례로 시험했다. 전환 키는 기존에 매핑된 F19와 Shift + Space였다.
양쪽 모두 연습 2회와 본 측정 8회가 끝났다. 첫 글자(ㄱ 또는 r)와 최종 문자열(가 또는 rk)은 각각 8/8 일치했다.
매번 빈 입력란에서 시작했다. 조합 중인 글자가 있을 때의 전환 비용은 포함하지 않았다.

| 실행 순서와 원자료 | 시작 시각(KST) | 부하 평균 1분 / 5분 / 15분 | 전환 키 → R 범위(ms) |
|---|---|---|---:|
| [기존 한영](measurements/typing-2026-12-14/f19.txt) | 15:12:48 | 18.77 / 24.82 / 33.67 | 359.577~600.143 |
| [자체 입력기](measurements/typing-2026-12-14/ime.txt) | 15:13:43 | 16.65 / 22.94 / 32.40 | 195.107~434.086 |

각 열은 해당 구간의 중앙값(ms)이다. 구간별 중앙값의 합은 전체 중앙값과 다를 수 있다.

| 방식 | 목표 | 표본 | 전환 키 → R | R → 창 도착 | 창 도착 → 첫 글자 | R → 첫 글자 | 전환 키 → 첫 글자 |
|---|---|---:|---:|---:|---:|---:|---:|
| 기존 | 전체 | 8 | 390.445 | 4.937 | 2.918 | 8.305 | 399.395 |
| 자체 | 전체 | 8 | 254.757 | 2.080 | 3.292 | 5.470 | 259.901 |
| 기존 | 한글 | 4 | 405.097 | 4.937 | 4.779 | 9.717 | 414.334 |
| 자체 | 한글 | 4 | 263.082 | 2.005 | 3.962 | 6.606 | 269.361 |
| 기존 | 영문 | 4 | 368.804 | 4.644 | 1.219 | 5.887 | 375.860 |
| 자체 | 영문 | 4 | 247.103 | 2.150 | 2.240 | 4.912 | 256.938 |

R → 첫 글자 최대값은 기존 11.214 ms, 자체 14.352 ms였다. 자체 입력기의 마지막 영문 시행에서
창 도착 후 12.293 ms가 걸렸다. 이 표본을 포함했다. 전체 시간에는 사용자가 다음 키를 누르기까지의 간격이
크게 작용한다. 두 실행의 순서와 부하, 전환 키가 다르고 R의 창 도착 시간도 달라 자체 입력기의 효과를
분리할 수 없다. 특히 50 ms 이내에 R을 누른 표본은 양쪽 모두 0개다. 기본 설정은 유지했다.

### 관측 방법과 검증

- [읽기 전용 세션 탭](https://developer.apple.com/documentation/coregraphics/cgevent/tapcreate%28tap%3Aplace%3Aoptions%3Aeventsofinterest%3Acallback%3Auserinfo%3A%29?language=objc)을 사용했다.
  시험 창에 포커스가 있을 때 F19 또는 Shift를 누른 상태의 Space 누름만 시각을 취한다.
  반복 입력과 프로세스 ID 또는 사용자 데이터가 붙은 이벤트를 제외해 기존 한영이 재전송한 F19를 거른다.
  키 이벤트를 수정하거나 전송하지 않는다. Shift를 처음 누른 시각은 포함하지 않는다.
- R은 창에 전달된 키 이벤트의 생성 시각을 사용한다. `CLOCK_UPTIME_RAW`와 비교해 나노초 또는 mach 틱 해석을 고른다.
  창의 `sendEvent:`에서 R을 처리하는 시각과 입력란이 조합 또는 삽입으로 처음 비어 있지 않게 된 시각을 잰다.
  키 접점부터 OS 이벤트 생성까지와 화면 표시까지는 포함하지 않는다. 원본 시각과 입력 문자열은 출력하지 않는다.
- 로그의 `target=0`은 영문, `target=1`은 한글이다. `gap_ms`, `delivery_ms`, `client_ms`, `letter_ms`,
  `total_ms`는 표의 시간 열 순서와 같다. 누락되거나 순서가 맞지 않는 구간은 -1이다.
  [집계 도구](../tools/typing_report.py)는 일치한 본 측정의 유효한 구간만 집계한다. 각 파일의 준비 순서,
  방향 교대, 간격 합, 완료 여부와 시작 입력 소스 복귀를 검사한다. 두 파일에서 본 측정 16회 모두 모든 구간이 유효했다.
- `sh tools/build_typing_lab.sh`의 컴파일, 서명 확인과 `--test` 시각·문자 판정·순서 검사 종료 0.
  `python3 tools/test_typing_report.py` 4개 통과. 실험 뒤 `hy-lab-source`의 활성화 상태 확인을 보완했다.
  최초 요청이 성공한 뒤 0.6초에 `enabled=0`으로 종료 4가 발생했으나 이후 별도 조회에서 1로 바뀌었다.
  쓰기는 한 번만 하고 0.1초 간격으로 최대 30회 기다린다. `sh experiments/ime/system/build.sh` 종료 0,
  즉시 반영·지연 반영·미반영 모의 검사 3개 통과. 변경 후 실제 재활성화는 하지 않았다.

### 재현

기존 한영을 켜 두고 ABC와 두벌식만 활성화한다. [Hanyeong Lab](../experiments/ime/README.md#safari와-rex에서-시험하기)은
등록 후 비활성 상태로 준비한다. 로그인 세션에서 아래 명령을 순서대로 실행한다.
앱을 다시 빌드하면 권한을 재확인한다. 기본 실행은 입력 모니터링을 요청하지 않는다.

```sh
sh tools/build_typing_lab.sh
app="$PWD/target/Hanyeong Typing Lab.app"
out=$(mktemp -d)
open -n -W "$app" --args --request
# 시험 앱만 입력 모니터링을 허용한 뒤 확인한다. listen=1, secure=0
open -n -W --stdout "$out/status" "$app" --args --check
cat "$out/status"
./target/hy-lab-source status
open -n -W --stdout "$out/f19.txt" "$app" --args --f19
./target/hy-lab-source enable && ./target/hy-lab-source select &&
    open -n -W --stdout "$out/ime.txt" "$app" --args --ime
```

입력 메뉴에서 원래 입력 소스로 복귀한 뒤 `./target/hy-lab-source disable`과 `./target/hy-lab-source status`로 확인한다.
시험 앱에 부여한 입력 모니터링 권한도 해제한다. 이번 실험은 원래 두벌식으로 복귀했고 실험 입력기 비활성화와
프로세스 정상 종료, Hanyeong Typing Lab의 `listen=0`, 내장과 REALFORCE_2의 기존 매핑을 확인했다.

```sh
# 새 측정은 아래 경로 대신 위의 $out을 사용한다.
out=docs/measurements/typing-2026-12-14
python3 tools/typing_report.py "$out/f19.txt" "$out/ime.txt"
python3 tools/test_typing_report.py
```

## 2026-12-14 키보드별 한영 키와 자체 입력기 연결

기준 `4033ea9` 작업 트리, macOS 27.2.1 arm64, rustc 1.100.0, Apple clang 21.0.0.
Rust release 빌드와 `-O2` AppKit 시험 창을 사용했다. 기존 앱, LaunchAgent, 키보드 설정을 백업하고
앱의 실행 파일 해시와 설정 사본을 검증했다. 설치 후 임시 서명 변경으로 접근성 항목을 삭제하고 다시 추가했다.

[입력 소스 관찰자](../crates/hanyeong-mac/src/source.rs)는 시작 시, 소스 변경 알림과 기존 기기 재확인 때
선택한 소스 ID와 번들 ID를 확인한다. [이벤트 탭](../crates/hanyeong-mac/src/tap.rs)은 해당 키에서만
이 결과를 읽는다. Hanyeong Lab이면 누름과 뗌을 Shift + Space로 바꿔 전달하고 F19를 다시 보내지 않는다.
[전환 판단](../crates/hanyeong-core/src/press.rs)은 반복을 억제하며 누르는 동안 소스가 달라져도 뗌을 같은 방식으로 처리한다.
소스 변경 알림 직전·직후의 경합, 단축키를 가로채는 앱, 보안 입력은 이번 시험 범위에서 제외했다.

### 설치본 확인

`cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets --offline -- -D warnings`,
`cargo test --locked --workspace --offline --quiet`(6+2+1+87+9+14=119개, 실패·무시 0),
`cargo build --release --locked --offline`, `sh tools/build_typing_lab.sh` 모두 종료 0.
공용 캐시가 사용 중이어서 전용 경로로도 빌드해 `./target/integration/release/hanyeong install --key right-command --target f19`로
업데이트했다. 설치본 서명 확인과 기존 `keyboards.v1`의 바이트 비교도 종료 0.

[전용 창](../tools/typing_lab.m)을 아래 두 모드로 실행했다. 첫 두 회는 내장 오른쪽 ⌘, 다음 두 회는
REALFORCE_2 오른쪽 Alt를 누른 뒤 각각 R·K를 입력하도록 안내했다. 창은 키보드 모델을 직접 식별하지 않는다.
기본 입력기 시험은 두벌식에서 시작했다. 자체 입력기 시험은 Hanyeong Lab을 선택하고 새 영문 세션에서 시작했다.
두 모드 모두 시험 앱은 전역 이벤트 탭을 설치하지 않았다(`listener=0`).

| 입력 소스 | 안내한 키보드 | 첫 글자 | 최종 문자열 | 소스 확인 |
|---|---|---:|---:|---|
| 기본 | 내장 | 2/2 | 2/2 | ABC → 두벌식 |
| 기본 | REALFORCE_2 | 2/2 | 2/2 | ABC → 두벌식 |
| 자체 | 내장 | 2/2 | 2/2 | Hanyeong Lab 유지 |
| 자체 | REALFORCE_2 | 2/2 | 2/2 | Hanyeong Lab 유지 |

```sh
app="$PWD/target/Hanyeong Typing Lab.app"
out=$(mktemp -d)
# ABC와 두벌식을 활성화하고 두벌식에서 시작
open -n -W --stdout "$out/system" "$app" --args --mapped-system
# Hanyeong Lab 등록 후 실행
./target/hy-lab-source enable && ./target/hy-lab-source select &&
    open -n -W --stdout "$out/ime" "$app" --args --mapped-ime
# 두 실행 모두 DONE controls=0 trials=4 correct=4 sameSource=1
```

### 키 통과 지연

15:21 변경 전 부하 평균 25.82 / 28.98 / 32.01. 기존 설치본에서 두 모델 매핑이 일치했다.
CLI의 `hanyeong probe --mode passthrough --count 2`는 터미널의 접근성 권한이 없어 종료 1.
업데이트 뒤에도 터미널에서는 같은 오류가 나서 접근성 권한을 받은 설치본에서 직접 확인했다.
변경 전 시간 표본이 없어 개선율은 계산하지 않았다.

```sh
open -g -n -W --stdout "$out/status" /Applications/hanyeong.app --args status
open -g -n -W --stdout "$out/pass" /Applications/hanyeong.app --args probe --mode passthrough --count 20 --gap-ms 60
```

15:29 부하 평균 42.01 / 54.38 / 46.14. 두 명령의 `open` 종료 0. 첫 표본이 최대값이었다.
설치본의 출력 중 관련 항목은 다음과 같다.

```text
접근성 권한: 있음
보안 입력: 꺼짐
hanyeong 실행 중: 1
gksdud 실행 중: 0
입력 소스 단축키(60): [65535, 80, 8388608], 켜짐 true, 대상 F-키로 맞춰져 있음
키보드 2 대 가운데 2 대에 걸려 있음
probe passthrough: 20번 가운데 20번 측정, 0번 놓침, hold 30ms, gap 60ms
  최소 1.262 ms, 중앙값 1.371 ms, p90 2.502 ms, 최대 45.530 ms
```

시험 후 사용자 요청에 따라 Hanyeong Lab 선택을 유지했다. `hy-lab-source status`에서
`current=dev.hanyeong.inputmethod.Lab registered=1 enabled=1 selectable=1 secure=0 running=1`을 확인했다.

## 2026-12-14 메뉴바 언어 표시와 입력 메뉴 단색 아이콘

`4033ea9` 작업 트리, macOS 27.2.1 arm64, rustc 1.100.0 release, Apple clang 21.0.0 `-O2`.
기존 한영 앱과 Hanyeong Lab을 각각 백업해 실행 파일과 비교한 뒤 둘 다 업데이트했다.
접근성 권한을 다시 부여하고 설치본의 `status`에서 접근성 있음, 보안 입력 꺼짐, 한영 프로세스 1개,
내장과 REALFORCE_2 매핑 2/2 일치를 확인했다. 키보드 설정 파일은 백업과 일치했다.

- [메뉴바 버튼](../crates/hanyeong-mac/src/tray.rs)은 폭 30pt를 유지한다. 기본 입력 소스는 TIS에서 읽고,
  Hanyeong Lab은 [활성 세션](../experiments/ime/Controller.m)이 보낸 모드를 표시한다.
  같은 로그인 세션의 다른 프로세스도 이 분산 알림을 받을 수 있다. 알림에 포함되는 값은
  `ko`, `en`, `idle` 중 하나다. 키 변환 여부는 기존처럼 TIS에서 확인한다.
- macOS 입력 메뉴는 [Apple 메뉴바 지침](https://developer.apple.com/design/human-interface-guidelines/the-menu-bar)에 따라
  검정과 투명 영역으로 만든 키보드 아이콘을 사용한다. 일반 화면 16×16px과 Retina 32×32px은 모두 16pt다.
  macOS가 등록된 파일을 `LabKeyboardTemplate.png`로 조회한 뒤에도 기존 메뉴는 파란 아이콘을 표시했다.
  입력 메뉴 프로세스를 다시 시작한 뒤 사용자가 단색 표시를 확인했다. 한영 앱의 한/A 전환도 직접 확인했다.
  Finder용 `AppIcon.icns`는 원본과 일치했다. 화면 테마 전환은 별도 시험하지 않았다.
- `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets --offline -- -D warnings`,
  `cargo test --locked --workspace --offline --quiet`(121개 통과, 실패·무시 0), `cargo build --release --locked --offline` 종료 0.
  설치 후에는 터미널 설치 완료 안내 문구를 새 표시 방식에 맞춰 수정하고 다시 빌드했다.
- `sh experiments/ime/system/build.sh`, `sh experiments/ime/build.sh`, `sh experiments/ime/verify.sh`,
  `sh tools/build_typing_lab.sh`와 두 앱의 `codesign --verify --strict` 종료 0. 언어 상태 검사 6개,
  조합·표시 검사 17개, 벤치마크 중 검사 880개와 현대 한글 음절 11,172자 검증을 통과했다.

다음 명령으로 접근성 권한을 받은 설치본에서 전후의 일반 키 통과 지연을 측정했다.

```sh
out=$(mktemp -d)
open -g -n -W --stdout "$out/status" /Applications/hanyeong.app --args status
open -g -n -W --stdout "$out/pass" /Applications/hanyeong.app --args probe --mode passthrough --count 20 --gap-ms 60
```

| 시점(KST) | 부하 평균 1분 / 5분 / 15분 | 관측 | 최소 | 중앙값 | p90 | 최대 |
|---|---|---:|---:|---:|---:|---:|
| 15:33 변경 전 | 29.30 / 46.39 / 44.80 | 20/20 | 1.178 ms | 1.370 ms | 4.101 ms | 49.219 ms |
| 15:39 변경 후 | 10.85 / 26.40 / 35.77 | 20/20 | 1.151 ms | 1.269 ms | 2.416 ms | 25.932 ms |

두 번 모두 첫 표본이 최대였다. 측정 시 부하가 다르며 이 값에는 언어 전환이나 메뉴바 표시까지의 지연이 포함되지 않는다.
시험 후 Hanyeong Lab은 `registered=1 enabled=1 selectable=1 secure=0 running=1`로 선택을 유지했다.

### 2026-12-14 메뉴바 버튼 간격 조정

같은 환경에서 [버튼 폭](../crates/hanyeong-mac/src/tray.rs)을 30pt에서 20pt로 줄인 뒤 14pt로 조정했다.
2배율 화면에서 한과 다음 아이콘 사이의 빈 공간은 30pt일 때 60px, 20pt일 때 50px였다.
AppKit 시험 버튼의 창 너비는 각각 46pt, 36pt, 30pt였다. 20pt와 14pt에서 버튼을 비트맵으로 그려
알파가 0.15를 넘는 픽셀을 세면 두 경우 모두 한 277개, A 147개, ↔ 148개였다.
세 글자 모두 좌우에 빈 픽셀이 남았다. 입력 소스와 키 매핑 코드는 변경하지 않았다.

두 빌드 모두 `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets --offline -- -D warnings`,
`cargo test --locked --workspace --offline --quiet`(121개 통과), `cargo build --release --locked --offline` 종료 0.
각 설치 직전에 앱과 설정을 백업했고, 14pt 설치 후 키보드 프로필은 최초 백업과 일치했다.

14pt 설치본에서 사용자가 메뉴바 간격을 확인했다. 앱의 `status`에서 접근성 권한과
내장 오른쪽 Command, REALFORCE_2 오른쪽 Alt의 F19 매핑을 확인했다. 두 기기 모두 설정과 일치했다.
보안 입력이 꺼진 상태에서 `probe --mode passthrough --count 20 --gap-ms 60`을 실행했다.

| 폭 | 시각(KST) | 시스템 부하(1/5/15분) | 측정 | 최소 / 중앙값 / p90 / 최대(ms) |
| --- | --- | --- | --- | --- |
| 20pt | 15:44:18 | 95.85 / 53.97 / 44.03 | 20/20 | 1.235 / 1.417 / 1.620 / 51.284 |
| 14pt | 15:48:24 | 136.48 / 101.25 / 67.95 | 20/20 | 1.218 / 1.490 / 4.021 / 37.829 |

이 검사는 키 이벤트가 통과하는 시간만 측정한다. 14pt 검사 전후 모두 Hanyeong Lab이 선택된 상태였다.
