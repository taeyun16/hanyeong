#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
app="target/Hanyeong TIS Lab.app"
mkdir -p "$app/Contents/MacOS"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.hanyeong.tis-lab</string>
<key>CFBundleExecutable</key><string>TISLab</string>
<key>CFBundleName</key><string>Hanyeong TIS Lab</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSUIElement</key><true/>
</dict></plist>
PLIST
xcrun clang -Wall -Wextra -Werror -fobjc-arc -O2 -framework AppKit -framework Carbon \
    tools/tis_lab.m -o "$app/Contents/MacOS/TISLab"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
xcrun clang -Wall -Wextra -Werror -O2 -framework Carbon tools/switch_observer.c -o target/tis-observer
