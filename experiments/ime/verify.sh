#!/bin/sh
# Run from a logged-in graphical macOS session after build.sh.
set -eu
cd "$(dirname "$0")/../.."
app="target/Hanyeong Composer.app/Contents/MacOS/ComposerLab"
date
uptime
for option in --test --view-test --bench --server-test; do
    echo "$option"
    "$app" "$option"
done
