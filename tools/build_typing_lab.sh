#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
app="target/Hanyeong Typing Lab.app"
mkdir -p "$app/Contents/MacOS"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.hanyeong.typing-lab</string>
<key>CFBundleExecutable</key><string>TypingLab</string>
<key>CFBundleName</key><string>Hanyeong Typing Lab</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
xcrun clang -Wall -Wextra -Werror -fobjc-arc -O2 -framework AppKit -framework Carbon \
    tools/typing_lab.m -o "$app/Contents/MacOS/TypingLab"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
"$app/Contents/MacOS/TypingLab" --test
