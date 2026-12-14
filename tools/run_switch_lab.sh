#!/bin/sh
# Run in the logged-in user's GUI session after building the isolated test app.
set -eu
umask 077
cd "$(dirname "$0")/.."
app="$PWD/target/Hanyeong Switch Lab.app"
out=$(mktemp -d "${TMPDIR:-/tmp}/switch-lab.XXXXXXXX")
echo "$out"
case ${1:-check} in
    request|check)
        open -g -n -W --stdout "$out/status" "$app" --args "--${1:-check}" || test -s "$out/status"
        cat "$out/status"
        exit ;;
    compare) modes="control smoke compare" ;;
    timing) modes="compare" ;;
    *) echo 'usage: sh tools/run_switch_lab.sh [check|request|compare|timing]' >&2; exit 2 ;;
esac
test -x ./target/switch-observer
date
uptime
for mode in $modes; do
    report="$out/$mode.csv"
    echo "$mode"
    if [ "$mode" = compare ]; then
        # Observer exits when this shell exits, or after 45 s.
        ./target/switch-observer > "$report.times" &
    fi
    open -W -n --stdout "$report" "$app" --args "--$mode" &
    job=$!
    sleep 0.4
    if pgrep -x SwitchLab >/dev/null; then open "$app"; fi
    wait "$job" || test -s "$report"
    cat "$report"
    grep -q '^DONE completed=1 restored=1$' "$report" || exit 1
done
uptime
date
python3 tools/switch_report.py "$out/compare.csv"
