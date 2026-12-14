#!/bin/sh
# Only stages files in target/. Registration is a separate action.
set -eu
cd "$(dirname "$0")/../../.."
app="target/Hanyeong Lab.app"
src=experiments/ime
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$src/system/Info.plist" "$app/Contents/Info.plist"
cp assets/AppIcon.icns "$app/Contents/Resources/"
# Keep the launcher artwork separate from the monochrome input menu template.
xcrun clang -Wall -Wextra -Werror -fobjc-arc -framework AppKit \
    "$src/system/menu-icon.m" -o target/hy-lab-menu-icon
target/hy-lab-menu-icon "$app/Contents/Resources"
plutil -lint "$app/Contents/Info.plist"
xcrun clang -Wall -Wextra -Werror -fobjc-arc -framework AppKit \
  "$src/system/verify-icon.m" -o target/hy-lab-verify-icon
target/hy-lab-verify-icon "$app"
set --
if [ -n "${HY_LAB_METRICS:-}" ]; then
    test -d "$HY_LAB_METRICS"
    set -- "-DHY_LAB_METRICS=\"$HY_LAB_METRICS/costs\""
fi
xcrun clang "$@" -Wall -Wextra -Werror -O2 -fobjc-arc -framework InputMethodKit -framework AppKit -framework Carbon \
  "$src/dubeol.c" "$src/Controller.m" "$src/system/main.m" -o "$app/Contents/MacOS/HanyeongLabIM"
codesign --force --sign - --options runtime "$app"
codesign --verify --strict "$app"
xcrun clang -Wall -Wextra -Werror -O2 -fobjc-arc -framework AppKit -framework Carbon \
  "$src/system/source.m" -o target/hy-lab-source
target/hy-lab-source --test
