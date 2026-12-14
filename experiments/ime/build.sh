#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
app="target/Hanyeong Composer.app"
mkdir -p "$app/Contents/MacOS"
xcrun clang -std=c11 -Wall -Wextra -Werror -O2 experiments/ime/dubeol.c experiments/ime/test_dubeol.c -o target/dubeol-test
target/dubeol-test
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.hanyeong.composer-lab</string>
<key>CFBundleExecutable</key><string>ComposerLab</string>
<key>CFBundleName</key><string>Hanyeong Composer</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>InputMethodConnectionName</key><string>dev.hanyeong.composer-lab_Connection</string>
<key>InputMethodServerControllerClass</key><string>HYLabController</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
xcrun clang -O2 -Wall -Wextra -Werror -fobjc-arc -framework AppKit -framework Carbon -framework InputMethodKit \
    experiments/ime/dubeol.c experiments/ime/Controller.m experiments/ime/Lab.m -o "$app/Contents/MacOS/ComposerLab"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
