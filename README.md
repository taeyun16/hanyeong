<p align="center"><img src="assets/icon.png" width="88" alt="한영 앱 아이콘"></p>

<h1 align="center">hanyeong · 한영</h1>

<p align="center"><b>Mac에서 키를 누르는 순간 한영을 전환하고, 키보드마다 원하는 배열을 쓰세요.</b></p>

<p align="center">
  <a href="#설치">설치</a> ·
  <a href="#접근성-권한">권한 설정</a> ·
  <a href="#자체-입력기-설치와-사용">자체 입력기</a> ·
  <a href="#키보드-설정">키보드 설정</a> ·
  <a href="#숫자열-fn">숫자열 Fn</a> ·
  <a href="#터미널에서-설정하기">CLI</a> ·
  <a href="#문제가-생기면">문제 해결</a>
</p>

기본 한영 키는 **오른쪽 Command**(⌘)입니다. MacBook에서는 그대로 쓰고, 책상에 연결한 Windows 키보드에서는
**오른쪽 Alt**로 한영을 전환할 수 있습니다. 펑션키가 없는 키보드에서는 **Menu + 5**를 F5로 쓸 수도 있습니다.

![한영 키보드 설정 창. REALFORCE_2에서 왼쪽 Alt와 Windows 키를 맞바꾸고 오른쪽 Alt에 한영 전환, Menu에 숫자열 Fn을 지정한 예시](docs/images/keyboard-settings.png)

*REALFORCE_2 설정 예시 · [Alt와 Windows 키 교환](#windows-키보드에서-command와-option-위치-바꾸기) · [Control 변경](#control을-caps-lock으로-쓰기) · [Menu로 F키 사용](#숫자열-fn)*

<details>
<summary>키를 누를 때 전환하면 무엇이 달라지나요?</summary>

macOS의 입력 소스 단축키는 키를 뗄 때 전환됩니다. 한영 키에서 손을 떼기 전에 G를 누르면
한글로 바꾸려던 첫 글자가 영문 `g`로 들어갈 수 있습니다. 한영은 누르는 순간 전환해 `ㅎ`을 입력할 수 있게 합니다.

<p align="center"><img src="docs/images/timing.png" width="760" alt="한영 키를 누른 채 G를 입력했을 때 전환 시점에 따른 첫 글자 차이"></p>

전환할 때 별도 팝업은 뜨지 않습니다. 메뉴바에서 **한**은 한글, **A**는 영문입니다.

</details>

## 키보드 설정

메뉴바의 **한**, **A** 또는 **↔**를 누르고 **키보드 설정…** 메뉴를 엽니다.
두벌식은 **한**, ABC와 미국식은 **A**로 표시됩니다. 자체 입력기에서는 현재 입력란의 언어를 표시합니다.
언어를 확인할 수 없으면 **↔**가 표시됩니다. 일시정지하면 표시가 흐려집니다.
처음이라면 [설치](#설치)와 [권한 설정](#접근성-권한)을 먼저 마치세요.

1. **키보드**에서 내장 키보드 또는 바꿀 외장 모델을 고릅니다. **Mac 배열 / PC 배열**은 화면의 키 위치와 기호만 바꿉니다.
2. **누르는 키**를 그림에서 클릭합니다. 숫자 패드처럼 그림에 없는 키는 아래 목록에서 고를 수 있습니다.
3. **새 기능**을 고르고 **이 키만 변경** 또는 **두 키 맞바꾸기**를 누릅니다. 여러 키를 이어서 편집해도 됩니다.
4. **변경 목록**에서 방향을 확인한 뒤 **적용**을 누릅니다. 선택한 모델에 바로 적용되고 다음 연결에도 유지됩니다.

그림에서 진한 파란색은 선택한 키, 옅은 파란색은 변경한 키입니다. 각 키의 첫 줄은 원래 키이고, 화살표 오른쪽은 새 기능입니다.
변경 목록의 행을 누르면 해당 키를 다시 편집할 수 있습니다.

### Windows 키보드에서 Command와 Option 위치 바꾸기

스페이스바 옆 Alt를 Mac의 ⌘처럼 쓰려면 외장 키보드를 고르고 **PC → Mac 예시**를 누르세요.
아래 네 가지 설정이 변경 목록에 들어갑니다. 필요한 항목만 남기거나 다른 키를 추가한 뒤 **적용**하세요.

| 실제로 누르는 키 | 새 기능 | 사용 예 |
|---|---|---|
| 왼쪽 Alt | 왼쪽 Command ⌘ | Alt + C로 복사 |
| 왼쪽 Windows | 왼쪽 Option ⌥ | Windows + ←로 단어 단위 이동 |
| 오른쪽 Alt | 한영 전환 | 오른쪽 Alt를 눌러 입력 언어 전환 |
| 오른쪽 Windows | 오른쪽 Option ⌥ | 오른손으로 Option 조합 사용 |

**왼쪽 두 키만** 바꾸려면 왼쪽 Alt를 선택하고 **새 기능 → 왼쪽 Command (Win) → 두 키 맞바꾸기 → 적용**을 누르세요.
오른쪽 키와 내장 키보드 설정은 그대로 유지됩니다.

### Control을 Caps Lock으로 쓰기

**누르는 키**에서 왼쪽 Control을, **새 기능**에서 Caps Lock을 고릅니다. 기존 Caps Lock을 어떻게 쓸지에 따라 버튼을 선택하세요.

| 선택한 버튼 | 왼쪽 Control을 누르면 | 기존 Caps Lock을 누르면 |
|---|---|---|
| **이 키만 변경** | Caps Lock | Caps Lock |
| **두 키 맞바꾸기** | Caps Lock | 왼쪽 Control |

오른쪽 Control은 두 경우 모두 유지됩니다. 문자, 방향키, Escape 등도 같은 방식으로 바꿀 수 있습니다.
그림과 목록에서 한영 전환용 F키를 제외한 120개 키 중 하나를 고를 수 있습니다.

### 한영 키만 옮기기

예를 들어 오른쪽 Alt로 전환하려면 **누르는 키 → 오른쪽 Option (Alt)**, **새 기능 → 한영 전환**을 선택한 뒤
**이 키만 변경 → 적용**을 누르세요. 한영 키는 모델마다 하나입니다. 새 키에 지정하면 이전 한영 키가 해제됩니다.

### 숫자열 Fn

F키가 없는 키보드에서 **Menu**처럼 잘 쓰지 않는 키를 선택하고 **새 기능 → 숫자열 Fn → 이 키만 변경 → 적용**을 누르세요.
그림의 숫자 아래에 F키 이름이 나타납니다. Menu가 없으면 오른쪽 Control 등 다른 키를 지정해도 됩니다.

| 평소에 누르는 키 | Menu를 누른 채 누르면 |
|---|---|
| `1`부터 `9`까지 | F1부터 F9까지 |
| `0` | F10 |
| `-` | F11 |
| `=` | F12 |

예를 들어 **5**는 그대로 숫자 5를 입력하고, **Menu + 5**는 F5, **Shift + Menu + 5**는 Shift + F5로 동작합니다.
지정한 키는 Fn 전용이 되어 단독으로 눌러도 원래 기능이 실행되지 않습니다.

- 모델마다 한 키를 지정할 수 있습니다. 누르는 동안 **다른 키보드의 숫자열에도** 적용됩니다. 별도 숫자 패드는 그대로입니다.
- 해당 기기가 연결되면 F20을 Fn 신호로 사용합니다. 한영 신호가 F20이면 F19를 사용합니다.
  다른 키보드의 같은 F키도 Fn으로 동작합니다. [동작 범위와 주의점](docs/keyboard-settings.md#숫자열-fn)

### 저장과 복원

| 하고 싶은 일 | 설정 창에서 할 일 |
|---|---|
| 변경 한 개만 해제 | 변경 목록의 `×`를 누른 뒤 **적용** |
| 아직 적용하지 않은 편집 취소 | **변경 취소** |
| 방금 적용한 설정 되돌리기 | **이전 설정 복원**을 눌러 직전 설정을 즉시 적용 |
| 선택한 모델의 설정 초기화 | **기본값으로 → 적용**을 눌러 공통 한영 키만 사용 |

**이전 설정 복원**은 한영을 실행한 동안 모델별로 직전 설정을 기억합니다. 편집 중이라면 **변경 취소**를 먼저 누르세요.

**적용**을 누르면 저장이 끝날 때까지 편집 버튼이 잠깁니다. 창은 이동하거나 닫을 수 있습니다.
저장에 실패하면 창 아래 안내를 확인하세요. 편집한 내용은 남아 있으므로 다시 적용하거나 **변경 취소**를 누를 수 있습니다.

같은 제조사·제품 ID의 외장 키보드는 설정을 공유합니다. 저장한 모델은 분리해도 목록에 **연결 대기**로 남습니다.
연결 대기 중에도 설정을 저장할 수 있으며 다시 연결하면 적용됩니다.
설정은 사용자별로 `~/Library/Application Support/hanyeong/keyboards.v1`에 저장합니다.

**일시정지**하면 키 위치 변경은 유지되고 숫자열 Fn 변환은 멈춥니다. 한영 키를 떼면 macOS가 이전 입력 소스로 전환할 수 있습니다.
Hanyeong Lab 안에서 언어만 바꾸려면 이때는 **Shift + Space**를 직접 누르세요.
**다시 켜기**로 재개하세요. **hanyeong 종료**를 누르면 앱이 변경한 키 매핑과 시스템 단축키가 원래대로 돌아갑니다.
저장한 설정은 남아 있으므로 Finder나 Spotlight에서 hanyeong을 열면 다시 적용됩니다.

## 설치

macOS 전용입니다. 로그인한 사용자 계정의 터미널에서 `sudo` 없이 실행하세요.
`/Applications`에 쓸 권한이 필요합니다. gksdud를 쓰고 있다면 먼저 종료하고 로그인 항목에서 빼 주세요.

| 원하는 동작 | 설치 순서 |
|---|---|
| macOS의 ABC와 두벌식을 오가며 키보드별 매핑 사용 | [한영 앱 설치](#소스에서-설치) → [접근성 허용](#접근성-권한) → [키보드 설정](#키보드-설정) |
| 입력 소스를 유지하면서 한글과 영문 전환 | 위 단계를 마친 뒤 [Hanyeong Lab 등록 및 선택](#자체-입력기-설치와-사용) |

> **v0.1.3에서 업데이트하는 경우** · v0.2.0부터 앱이 `/Applications`에 설치됩니다.
> 기존 사용자 폴더의 앱은 새 로그인 항목 등록에 성공한 뒤 정리합니다. 설치 후 [접근성 권한](#접근성-권한)을 확인하세요.

### Homebrew로 설치

```sh
brew install taeyun16/tap/hanyeong && hanyeong install
```

이미 Homebrew로 설치했다면 `brew update && brew upgrade taeyun16/tap/hanyeong`을 실행한 뒤
[기존 옵션으로 다시 설치](#업데이트와-제거)하세요. `hanyeong version`으로 CLI 버전을 확인할 수 있습니다.

### 소스에서 설치

Rust 1.88 이상과 Xcode 또는 Command Line Tools가 필요합니다. 저장소 루트에서 실행하세요.

```sh
cargo build --release --locked -p hanyeong && ./target/release/hanyeong install
```

앱은 **`/Applications/hanyeong.app`**에 설치되고 현재 사용자의 로그인 항목에 등록되어 바로 실행됩니다.
기존 `~/Applications/hanyeong.app`은 같은 사용자가 설치한 한영 앱인지 확인한 뒤 새 로그인 항목 등록에 성공하면 정리합니다.
처음 설치했다면 [접근성 권한](#접근성-권한)을 허용하세요.

저장소에서 직접 빌드했다면 이 문서의 `hanyeong` 명령 대신 `./target/release/hanyeong`을 사용하세요.
설치한 앱의 상태는 `/Applications/hanyeong.app/Contents/MacOS/hanyeong status`로도 확인할 수 있습니다.

<details>
<summary>설치 스크립트 또는 Cargo로 설치하기</summary>

**설치 스크립트**는 [GitHub Releases](https://github.com/taeyun16/hanyeong/releases)에서 Apple Silicon·Intel 겸용 실행 파일을 받아
체크섬을 확인하고 `~/.local/bin`에 둡니다. 앱 설치까지 자동으로 진행합니다.

```sh
curl -fsSL https://raw.githubusercontent.com/taeyun16/hanyeong/main/install.sh | sh
```

**Cargo**로 원격 저장소의 소스를 빌드하려면 다음 명령을 실행하세요.

```sh
cargo install --locked --git https://github.com/taeyun16/hanyeong hanyeong && hanyeong install
```

</details>

### 접근성 권한

1. **시스템 설정 → 개인정보 보호 및 보안 → 기기 제어 및 데이터 접근**을 엽니다.
   macOS 27.2.1의 한국어 메뉴 이름입니다. 영어로는 **Device Control and Data Access**이며, 일부 버전에서는 **손쉬운 사용**으로 표시됩니다.
2. **hanyeong**을 켭니다. 목록에 없으면 `+`를 누르고 **⌘⇧G**로 `/Applications/hanyeong.app`을 입력해 추가합니다.
3. 메뉴바에 **한**, **A** 또는 **↔**가 나타나는지 확인합니다. 로그인 항목이 약 10초 간격으로 다시 시도합니다.

**업데이트 후 스위치가 켜져 있는데도 표시가 없다면** [로그](#잘-켜져-있는지-확인하기)에서 접근성 권한 오류를 확인하세요.
임시 서명이 바뀌면 기존 항목이 남아 있을 수 있습니다. 이때는 **hanyeong**만 `−`로 제거한 뒤 2단계에서 새 앱을 다시 추가하세요.
일반 사용에는 터미널이나 Hanyeong Lab에 별도 접근성 또는 입력 모니터링 권한을 줄 필요가 없습니다.

<p align="center"><img src="docs/images/accessibility.png" width="472" alt="접근성 권한 목록에서 hanyeong이 켜진 모습"></p>

메뉴를 찾기 어려우면 아래 명령으로 권한 화면을 열 수 있습니다. 권한은 직접 켜 주세요.

```sh
open 'x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Accessibility'
```

한영은 한영 전환과 숫자열 Fn 조합을 처리하기 위해 키 이벤트에 접근합니다. 입력한 내용을 저장하거나 전송하지 않습니다.

### 자체 입력기 설치와 사용

**Hanyeong Lab**은 선택 사항인 실험용 두벌식 입력기입니다. 한영 앱의 `install` 명령은 이 입력기를 설치하지 않습니다.

1. [처음 등록할 때](experiments/ime/README.md#처음-등록할-때)의 명령으로 입력기를 빌드하고 `~/Library/Input Methods/`에 등록합니다.
2. macOS 입력 메뉴에서 **Hanyeong Lab**을 선택합니다. 입력 메뉴는 단색 키보드 아이콘으로 표시됩니다.
3. 새 입력란에서 **A**가 보일 때 **한영 키 → r → k → 한영 키 → r → k**를 차례로 누릅니다.
   공백 없이 `가rk`가 입력되고 한영 앱의 표시가 **A → 한 → A**로 바뀌면 정상입니다. 내장 오른쪽 ⌘와 외장 오른쪽 Alt 등 모델별 키를 그대로 씁니다.

새 입력 세션은 영문으로 시작합니다. 한자 변환과 앱 간 언어 유지는 아직 지원하지 않습니다.
기본 방식으로 돌아가려면 입력 메뉴에서 ABC나 두벌식을 선택하세요. 한영 키로 전환할 때 Hanyeong Lab이 다시 선택되면
[입력기를 비활성화](experiments/ime/README.md#시험을-마칠-때)하세요.

### 업데이트와 제거

새 실행 파일을 받은 뒤 `hanyeong install`을 다시 실행하세요. `--key`나 `--target`을 사용했다면 같은 옵션을 지정하세요.
모델별 설정은 유지됩니다. 소스에서 설치했다면 새 소스에서 [빌드와 설치](#소스에서-설치)를 다시 실행하세요.
자체 입력기를 쓴다면 [Hanyeong Lab도 별도로 업데이트](experiments/ime/README.md#입력기-업데이트)하세요.

<details>
<summary>권한 유지하기 · 업데이트할 때 같은 서명 사용하기 (선택)</summary>

이 Mac에서 한영 전용 서명 인증서를 한 번 만들어 두면 설치할 때마다 같은 인증서로 서명할 수 있습니다.
인증서는 로그인 키체인에만 들어가고 시스템의 신뢰 설정은 바꾸지 않습니다. 서명 방식이 바뀌면 권한을 다시 확인하세요.
소스에서 설치한다면 저장소 루트에서 아래 명령을 실행하세요. 기존에 사용한 `--key`와 `--target` 옵션도 유지하세요.

```sh
sh tools/setup_signing.sh --create && ./target/release/hanyeong install
```

다른 방법으로 설치했다면 [서명 설정 스크립트](tools/setup_signing.sh)를 내려받아 `sh setup_signing.sh --create`를 한 번 실행한 뒤
`hanyeong install`로 다시 설치하세요.

</details>

#### 제거하기

제거하려면 `hanyeong uninstall`을 먼저 실행해 키 설정을 되돌리고 로그인 항목과 앱을 지웁니다.
그다음 설치 방법에 따라 `brew uninstall hanyeong`, `rm ~/.local/bin/hanyeong` 또는 `cargo uninstall hanyeong`을 실행하세요.
사용자가 저장한 모델별 설정 파일과 Hanyeong Lab은 남습니다. [입력기 제거 방법](experiments/ime/README.md#시험을-마칠-때)도 참고하세요.

## 잘 켜져 있는지 확인하기

```sh
hanyeong status
tail -n 10 ~/Library/Logs/hanyeong.log
```

`status`에서 `hanyeong 실행 중`, **입력 소스 단축키**, **키보드별 매핑**을 확인합니다.
예를 들어 기본 설정으로 두 대를 연결했다면 각 키보드에 `right-command → f19`가 보이고
마지막 줄에 `키보드 2 대 가운데 2 대에 걸려 있음`이 표시됩니다.

`접근성 권한: 없음`은 조회 명령을 실행한 프로세스의 결과입니다. 메뉴바에 한영 앱이 보이고 최신 로그에
`준비됐습니다`가 나온다면 로그인 항목으로 실행된 앱은 권한을 받은 상태입니다. 앱을 쓰기 위해 터미널에 별도 권한을 줄 필요는 없습니다.

### 입력이 밀릴 때

1. 한영 메뉴에서 **입력 지연 진단**을 켭니다. 기본값은 꺼짐이며 앱을 다시 열면 초기화됩니다.
2. 평소처럼 입력하고 한영 전환을 몇 차례 해봅니다. 아래 명령으로 로그를 확인합니다.
3. 진단을 마치면 같은 메뉴를 다시 눌러 끕니다. 이미 모은 표본은 다음 확인 때까지 로그에 나올 수 있습니다.

```sh
tail -f ~/Library/Logs/hanyeong.log
```

평소 약 30초마다, 그리고 앱을 종료할 때 새 표본이 있으면 평균·최대 시간과 50ms 이상 걸린 횟수를 표시합니다.

| 로그 항목 | 측정하는 구간 |
|---|---|
| 일반 키 도착 대기 | macOS가 이벤트를 만든 뒤 한영이 받기까지 걸린 시간입니다. 일반 키 누름은 자동 반복을 포함해 첫 번째부터 16회마다 한 번 측정합니다. |
| 한영 이벤트 생성·전송 | 기본 방식에서 전환용 키 누름과 뗌을 만들어 macOS에 보내는 두 호출을 마칠 때까지 걸린 시간입니다. Hanyeong Lab에서는 이 이벤트를 새로 만들지 않아 이 항목의 표본이 쌓이지 않습니다. |

일반 키 대기가 길다면 같은 시점의 시스템 부하를 확인하세요. 두 값이 작아도 macOS가 입력 소스를 바꾸거나
사용 중인 앱이 글자를 표시하는 단계에서 지연될 수 있습니다. 진단은 키 이름, 입력한 글자, 개별 입력 시각을 기록하지 않습니다.
터미널에서 직접 실행할 때는 `hanyeong run --diagnostics`로 켜고 같은 터미널에서 결과를 볼 수 있습니다.

## 문제가 생기면

| 증상 | 확인할 내용 |
|---|---|
| 메뉴바에 한영 앱이 보이지 않음 | [최근 로그](#잘-켜져-있는지-확인하기)를 확인하세요. 권한 안내가 나오면 [접근성 권한](#접근성-권한)에 전역 앱을 추가하세요. 메뉴에서 종료했다면 응용 프로그램 폴더에서 hanyeong을 여세요. |
| 메뉴에 **키보드 설정…** 이 없음 | [설치한 버전](#설치)을 확인하세요. 터미널 실행 파일을 업데이트한 뒤에는 해당 실행 파일로 `install`을 다시 실행하세요. |
| **적용** 버튼이 비활성화됨 | **이 키만 변경** 또는 **두 키 맞바꾸기**를 눌러 변경 목록에 추가했는지, 한영 전환 키가 하나 있는지 확인하세요. 시스템 매핑을 포함해 키보드당 최대 64개를 지원합니다. |
| PC 배열을 선택해도 키가 그대로임 | **PC → Mac 예시** 또는 개별 키 변경으로 목록을 채운 뒤 **적용**하세요. 키보드 자체의 Mac/Windows 모드와 macOS 보조 키 설정도 확인하세요. |
| 숫자열 Fn이 동작하지 않음 | 일시정지나 보안 입력 중에는 변환이 멈춥니다. 키보드 자체의 Fn·미디어 키는 선택할 수 없습니다. Menu 등 목록에 있는 키를 지정하세요. |
| `/Applications`에 설치할 수 없음 | 폴더 쓰기 권한과 같은 이름의 앱을 확인하세요. 다른 앱이나 다른 사용자가 설치한 한영은 덮어쓰지 않습니다. |
| 로그인 항목 등록 실패 | Mac에 로그인한 사용자의 터미널에서 기존 옵션으로 다시 설치하세요. 계속 실패하면 함께 출력된 `launchctl` 오류를 확인하세요. |
| gksdud 실행 중이라는 메시지 | gksdud를 종료하고 로그인 항목에서도 제거하세요. |
| 강제 종료 후 키 설정이 남음 | 한영을 다시 켰다가 종료하거나 한영이 꺼진 상태에서 `hanyeong restore`를 실행하세요. |

## 터미널에서 설정하기

### 기본 한영 키

공통 한영 키를 오른쪽 Option으로 바꾸려면 다음 명령을 실행합니다. 모델별로 한영 전환 키를 따로 지정했다면 그 설정이 우선합니다.

```sh
hanyeong install --key right-option
```

- `--key`로 `right-command`(기본), `right-option`, `right-control`, `caps-lock` 중 하나를 선택합니다.
- `--target`은 한영 전환 신호로 사용할 F키입니다. `f13`부터 `f20` 중 다른 곳에서 쓰지 않는 키를 고릅니다. 기본값은 `f19`입니다.

### 키보드별 규칙

`hanyeong status`에서 외장 키보드의 모델 ID를 찾습니다. 예를 들어 REALFORCE_2는 `08ac:0301`입니다.
기기 목록만 나오면 VendorID와 ProductID에서 `0x`를 빼고 콜론으로 연결하세요. 내장 키보드는 `internal`입니다.

먼저 `status`에 규칙을 넣으면 설정을 바꾸지 않고 현재 매핑과 비교할 수 있습니다.

```sh
hanyeong status --keyboard 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option,menu=fn
```

앱에 적용하려면 `install`을 사용합니다. 아래 예시는 외장에 PC → Mac 예시와 숫자열 Fn을 적용하고, 내장에서는 왼쪽 Control과 Caps Lock을 맞바꿉니다.

```sh
hanyeong install \
  --keyboard 08ac:0301,left-alt=command,left-win=option,right-alt=hangul,right-win=option,menu=fn \
  --keyboard internal,left-control=caps-lock,caps-lock=left-control
```

> `install --keyboard`는 **지정한 모델의 규칙 전체를 교체**합니다. 유지할 규칙도 함께 적으세요. 생략한 모델의 설정은 유지됩니다.

| 표기 | 의미 |
|---|---|
| `물리키=대상키` | 한 방향으로 변경합니다. 두 키를 맞바꾸려면 양방향을 모두 적습니다. |
| `left-win`, `right-win` | 왼쪽·오른쪽 Command(Windows) |
| `left-alt`, `right-alt` | 왼쪽·오른쪽 Option(Alt) |
| `command`, `option` | 원본 키의 좌우에 맞춰 지정하는 약칭입니다. |
| `hangul` | 이 모델의 한영 전환 키입니다. 생략하면 공통 한영 키를 상속합니다. |
| `fn` | [숫자열 Fn](#숫자열-fn) 전용 키입니다. |

`hanyeong help`에서 지원하는 키 이름을 확인하세요. `run`에도 같은 옵션을 쓸 수 있습니다.
터미널에서 `hanyeong run`을 직접 실행하려면 메뉴바 앱을 종료하고 해당 터미널에 접근성 권한을 허용하세요. Ctrl+C를 누르면 설정을 되돌립니다.

## 동작 원리

[gksdud](https://github.com/codingnoye/gksdud)의 한영 전환 방식을 Rust로 구현했습니다. 키보드마다 지정한 한영 키를 공통 신호로 매핑합니다.
기본 신호는 F19이며, 현재 선택한 입력 소스에 따라 누름을 처리하는 방식이 달라집니다.

```mermaid
flowchart LR
    A["키보드별 한영 키"] -->|"키보드 매핑"| B["F19 누름"]
    B -->|"기본 방식"| C["F19 누름과 뗌을 즉시 전달"]
    C --> D["이전 입력 소스 선택"]
    B -->|"Hanyeong Lab 선택 중"| E["같은 이벤트를 Shift + Space로 변환"]
    E --> F["입력기 안에서 한글과 영문 전환"]
```

기본 방식에서 ABC와 두벌식이 번갈아 나오려면 두 입력 소스를 모두 등록해 두세요.
자체 입력기에서는 Shift를 따로 누를 필요가 없습니다. 사용 중인 앱이 Shift + Space를 먼저 처리하면 전환이 안 될 수 있습니다.

한영은 모델별 키 매핑과 원래 단축키를 기록하고, 종료할 때 직접 바꾼 값만 복원합니다.
다른 프로그램이 그 뒤에 변경한 값은 유지합니다. 시스템 단축키를 읽고 쓰는 바로 그 순간에 다른 프로그램이
같은 단축키를 바꾸면 한쪽의 변경이 사라질 수 있습니다.

- 화면 잠금 중에는 키 입력을 받지 못합니다. 보안 입력 중에는 한영 전환이 키를 뗄 때 일어날 수 있습니다.
- 키보드 연결·분리 알림을 받고 매핑을 다시 확인합니다. 평소에는 30초마다 확인합니다.
- 다른 도구와 키 이벤트를 반복해서 주고받는 상황을 감지하면 2초 동안 전환 처리를 멈춥니다.
- [키보드 설정과 복원 방식](docs/keyboard-settings.md)에서 모델 식별, 저장 파일, Fn 신호 처리를 더 자세히 설명합니다.
- [전환 지연 실험](docs/switch-latency.md)에는 기본 F19 방식과 [별도 입력기 Hanyeong Lab](experiments/ime/README.md)의 검증 결과가 있습니다. 일반 설치에는 실험 입력기가 포함되지 않습니다.

<details>
<summary>초기 버전의 성능 측정과 gksdud 비교</summary>

2026년 11월 16일 같은 Mac에서 gksdud 2.1.1, 도구 없음, 한영 순으로 세 차례 측정했습니다.
키보드 설정 창과 숫자열 Fn을 추가하기 전의 수치입니다.

| 항목 | gksdud 2.1.1 | 당시 한영 |
|---|---|---|
| 유휴 상태 30초간 CPU 시간 | 0.16~0.29초 | 0.00~0.01초 |
| 같은 30초간 문맥 전환 | 903~2,031회 | 18~67회 |
| 메모리 | 27~28 MB | 12 MB |
| 실행 파일 크기 | 3.28 MB | 0.45 MB |

일반 키 입력 지연은 측정에서 차이를 구분할 수 없었습니다. 이후 한영 단독 측정에서 합성 F19를 보낸 뒤
한영이 다시 보낸 F19 누름을 관측하기까지 중앙값은 5.6ms였습니다. 첫 글자가 새 언어로 입력되기까지의 시간은
측정하지 못해 gksdud와 전환 속도를 비교할 수 없었습니다. [측정 기록](docs/perf-progress.md)과
[전환 경로별 분석](docs/switch-latency.md)을 참고하세요.

</details>

## 개발

| 경로 | 역할 |
|---|---|
| [hanyeong-core](crates/hanyeong-core/src) | 키 매핑, 입력 이벤트 판단, 설정 검증과 복원 |
| [hanyeong-mac](crates/hanyeong-mac/src) | macOS 이벤트 탭, HID, 메뉴바와 [AppKit 설정 창](crates/hanyeong-mac/src/Settings.m) |
| [hanyeong](crates/hanyeong/src) | CLI, 설치, 실행과 설정 저장 |

외부 Rust 크레이트를 사용하지 않습니다. macOS 시스템 호출에 필요한 `unsafe`는 `hanyeong-mac`에서만 허용합니다.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

[설정 창 검사](docs/keyboard-settings.md#네이티브-화면-검사)는 실제 키 매핑을 바꾸지 않고 실행할 수 있습니다.
실기기 측정용 `hanyeong probe`는 모드에 따라 입력 소스가 바뀔 수 있습니다.
[기여 방법](CONTRIBUTING.md) · [검사 규칙](CLAUDE.md) · [측정 기록](docs/perf-progress.md)
