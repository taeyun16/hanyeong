# 한영 두벌식 조합 실험

다른 앱에서도 키보드별 한영 키를 쓰려면 **[Hanyeong Lab 등록](#처음-등록할-때)**부터 진행하세요.
아래의 Composer 빌드와 측정 도구는 생략해도 됩니다.

**Hanyeong Composer**는 자기 창에서만 한글과 영문을 전환하는 macOS 실험 앱입니다.
기존 한영을 그대로 실행해도 됩니다. 시스템에 입력기를 등록하거나 키 매핑을 바꾸지 않으며 접근성 권한을 요청하지 않습니다.

## 실행하기

저장소 루트에서 다음 명령을 실행합니다. Xcode 또는 Command Line Tools가 필요합니다.

```sh
sh experiments/ime/build.sh
open "target/Hanyeong Composer.app"
```

시작 모드는 영문입니다. **Shift + Space**로 전환하고 창 오른쪽 위에서 현재 모드를 확인합니다.
기존 한영 키는 계속 macOS의 입력 소스를 전환합니다. 실험할 때는 Shift + Space를 사용하세요.
창을 닫으면 입력한 내용이 사라집니다.

| 확인할 동작 | 입력 순서 | 예상 결과 |
|---|---|---|
| 겹받침 이동 | 한글에서 `r k q t` 뒤 `k` | 값 → 갑사 |
| 조합 중 전환 | 한글에서 `r k` → Shift + Space → `r k` | 가rk |
| 자음만 입력한 뒤 전환 | 한글에서 `r` → Shift + Space → `k` | ㄱk |
| 한 키씩 삭제 | 한글에서 `r h k r` 뒤 Delete 반복 | 곽 → 과 → 고 → ㄱ → 빈칸 |
| 된소리 | 한글에서 Shift + R → `k` | 까 |

표의 공백은 키를 구분하는 표시입니다. 영문 ANSI 키 위치를 기준으로 합니다.
한자 변환, 다른 한글 자판, 사용자 사전, 재변환과 다른 앱의 입력란은 이 실험 범위에 포함되지 않습니다.

## 무엇을 검증했나

- [두벌식 조합기](dubeol.c)는 미완성 음절의 초성·중성·종성만 보관합니다.
  [유니코드 한글 음절 조합 규칙](https://www.unicode.org/versions/Unicode16.0.0/core-spec/chapter-3/)에 따라 현대 한글을 구성합니다.
  [독립 검사](test_dubeol.c)는 자판 순서로 11,172개 음절을 모두 입력해 유니코드 순서와 비교하고 입력 횟수만큼 지웁니다.
- [컨트롤러](Controller.m)는 조합 중인 음절을 표시하고 전환 때 한 번만 확정합니다.
  Shift + Space를 누르고 있어도 한 번만 전환합니다. Command·Option·Control 조합은 앱으로 돌려보냅니다.
- [실험 창](Lab.m)은 같은 프로세스의 AppKit 입력란과 조합기를 연결합니다.
  입력 내용은 파일로 남기지 않습니다. 테스트 모드에서만 고정 예시를 만들고 결과를 출력합니다.

## 검증하기

```sh
sh experiments/ime/verify.sh
```

로그인한 macOS 그래픽 세션에서 실행합니다. 아래 검사는 전용 창 내부에만 이벤트를 전달합니다.

| 옵션 | 검증 범위 |
|---|---|
| `--test` | 두 입력란의 조합 분리, 겹받침, 삭제, 선택 영역 교체와 단축키 |
| `--view-test` | 숨겨진 창에 Shift + Space와 R·K를 두 차례 보내 가rk 확인 |
| `--bench` | 숨겨진 창에서 전환과 첫 입력을 방향별 200회 측정 |
| `--server-test` | 앱 번들에서 IMKServer를 초기화하고 번들 ID 일치 확인 |

[실측 기록](../../docs/perf-progress.md#2026-12-14-두벌식-조합-실험-앱)을 참고하세요.
Composer의 검증 범위는 서버 초기화와 창 내부 동작까지입니다.

## Safari와 Rex에서 시험하기

**Hanyeong Lab**은 같은 조합기를 사용하는 별도 [시스템 입력기](system/main.m)입니다.
이 입력기를 선택하면 다른 앱에서도 키 입력을 처리합니다. 시험만 할 경우 확인을 마친 뒤 원래 입력 소스로 돌아가세요.
기존 한영 앱의 설치 위치와 F19 설정은 바뀌지 않습니다. [실제 입력 결과](../../docs/perf-progress.md#2026-12-14-safari와-rex에서-시스템-입력기-확인)를 기록했습니다.

### 처음 등록할 때

로그인한 Mac의 터미널에서 저장소 루트를 기준으로 실행합니다. 빌드만 하면 `target/`에 생성됩니다.
먼저 `status`의 `current`로 기존 입력 소스를 확인하세요. 빌드에는 Xcode 또는 Command Line Tools가 필요합니다.

```sh
sh experiments/ime/system/build.sh && ./target/hy-lab-source status
```

처음 설치할 때만 아래 명령으로 복사하고 등록하세요. 기존 앱이 있다면 [입력기 업데이트](#입력기-업데이트)를 따르세요.

```sh
(
    set -e
    dest="$HOME/Library/Input Methods/Hanyeong Lab.app"
    if [ -e "$dest" ] || [ -L "$dest" ]; then
        echo "기존 입력기가 있어 중단합니다. 입력기 업데이트 절차를 확인하세요." >&2
        exit 1
    fi
    mkdir -p "$HOME/Library/Input Methods"
    ditto "target/Hanyeong Lab.app" "$dest"
    codesign --verify --strict "$dest"
    ./target/hy-lab-source register
    ./target/hy-lab-source enable
)
```

이미 복사한 입력기를 다시 켜려면 `registered=0`일 때만 `./target/hy-lab-source register`를 실행하고
`./target/hy-lab-source enable`을 실행합니다.
`enabled=0`이 계속되면 시스템 설정 → 키보드 → 입력 소스 편집에서 Hanyeong Lab을 추가합니다.
입력 메뉴에서 Hanyeong Lab을 선택하거나 `./target/hy-lab-source select`를 실행하세요.
`./target/hy-lab-source status`에서 `current=dev.hanyeong.inputmethod.Lab`과 `enabled=1`을 확인합니다.

### 입력 확인

새 입력 세션은 영문으로 시작합니다. 두 앱에서 **Shift + Space → R → K → Shift + Space → R → K**를
각각 누릅니다. R과 K를 누를 때는 Shift를 뗍니다.

이 저장소의 키 매핑 연동 버전을 실행 중이라면 위 순서의 Shift + Space 대신 각 키보드에서 지정한
**한영 전환** 키를 눌러도 됩니다. [두 키보드 시험 기록](../../docs/perf-progress.md#2026-12-14-키보드별-한영-키와-자체-입력기-연결)을 참고하세요.

- Safari에서 [로컬 시험 페이지](system/test.html)를 열어 `가rk` 일치 표시를 확인합니다.
- Rex에서는 아래 명령을 실행한 뒤 **한영 검사 >** 표시가 있을 때만 시험 문구를 입력하고 Enter를 누릅니다.
  [검사 프로그램](system/terminal.py)은 최대 3분간 한 줄을 기다립니다. 파일에는 판정만 기록합니다.

```sh
dir=$(mktemp -d) && python3 experiments/ime/system/terminal.py "$dir/result"
```

### 입력기 업데이트

1. macOS 입력 메뉴에서 ABC나 두벌식을 선택합니다. 새 소스에서 `sh experiments/ime/system/build.sh`를 실행합니다.
2. `./target/hy-lab-source disable`을 실행하고 `enabled=0`을 확인합니다.
   `running`이 0으로 내려가지 않으면 작업을 저장한 뒤 로그아웃하고 다시 로그인하세요.
3. Finder의 **이동 → 폴더로 이동…**에서 `~/Library/Input Methods/`를 엽니다.
   기존 `Hanyeong Lab.app`을 이 폴더 밖으로 옮겨 백업합니다.
4. [처음 등록할 때](#처음-등록할-때)의 복사 및 등록 명령으로 새 앱을 설치하고 Hanyeong Lab을 다시 선택합니다.
   이전 버전으로 돌아가려면 같은 순서로 새 앱을 폴더 밖으로 옮기고 백업을 원래 위치에 돌려놓은 뒤 등록과 활성화를 진행하세요.

### 시험을 마칠 때

입력 메뉴에서 원래 입력 소스를 선택합니다. 시작할 때 두벌식이었다면 `./target/hy-lab-source korean`,
ABC였다면 `./target/hy-lab-source abc`로도 돌아갈 수 있습니다.

```sh
./target/hy-lab-source disable
./target/hy-lab-source status
```

`current`가 시작할 때와 같고 `enabled=0`인지 확인합니다. 비활성화해도 사용자 입력기 폴더에 번들이 남습니다.
완전히 제거하려면 `running=0`일 때 Finder에서 `~/Library/Input Methods/Hanyeong Lab.app`만 휴지통으로 옮기세요.
한영 앱과 키보드별 설정은 그대로 남습니다.

### 메뉴 아이콘 크기 확인

메뉴 아이콘은 일반 화면용 16×16px과 Retina용 32×32px 모두 16pt입니다. 기존 256pt 버전에서 바꿨다면
`menu=LabKeyboardTemplate.png size=16.0x16.0pt`인지 확인하고, 시스템 설정에 이전 크기가 남으면 설정 앱을 종료한 뒤 다시 여세요.

### 메뉴바에서 현재 언어 확인

macOS 입력 메뉴에는 [단색 키보드 아이콘](system/menu-icon.m)을 씁니다. Finder용 앱 아이콘은 기존 색상을 유지합니다.
한영 앱의 메뉴바 버튼은 활성 입력 세션에 따라 **한** 또는 **A**로 바뀝니다. 대기 상태에서는 **↔**로 표시됩니다.
입력기는 같은 로그인 세션에서 분산 알림으로 `ko`, `en`, `idle` 중 하나만 알립니다.
이 알림에 키, 입력 문자열, 앱 이름은 포함하지 않습니다. 앱 재시작 시에는 현재 모드를 다시 요청합니다.

### 선택 사항인 처리 시간 측정

기본 빌드는 시간을 기록하지 않습니다. 측정하려면 최초 등록 전 빌드 명령을 아래 명령으로 바꿉니다.

```sh
metrics=$(mktemp -d) &&
    (umask 077 && touch "$metrics/costs") &&
    HY_LAB_METRICS="$metrics" sh experiments/ime/system/build.sh
```

[측정 코드](system/metrics.h)는 Safari·WebKit 또는 Rex 분류와 전환 및 다음 알파벳 처리 시간(ns)만
`$metrics/costs`에 기록합니다. 입력 내용과 키 코드는 기록하지 않습니다. 파일 생성 후 30분 이내,
프로세스당 최대 16쌍입니다. 종료 후 `mv "$metrics/costs" "$metrics/costs.finished"`로 기록을 닫습니다.
