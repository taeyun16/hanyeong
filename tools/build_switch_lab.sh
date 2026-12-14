#!/bin/sh
# Build the isolated, ad-hoc signed test app. No installation or launch.
set -eu
cd "$(dirname "$0")/.."
app="target/Hanyeong Switch Lab.app"
mkdir -p "$app/Contents/MacOS"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.hanyeong.switch-lab</string>
<key>CFBundleExecutable</key><string>SwitchLab</string>
<key>CFBundleName</key><string>Hanyeong Switch Lab</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
xcrun clang -O2 -Wall -Wextra -Werror -fobjc-arc -framework AppKit -framework Carbon \
    -framework ApplicationServices tools/switch_lab.m -o "$app/Contents/MacOS/SwitchLab"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
printf '%s/%s\n' "$PWD" "$app"
xcrun clang -O2 -Wall -Wextra -Werror -framework Carbon tools/switch_observer.c -o target/switch-observer
