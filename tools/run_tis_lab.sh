#!/bin/sh
# Explicit, finite experiments. Each one changes the real keyboard input source.
set -eu
umask 077
cd "$(dirname "$0")/.."
case ${1:-} in
    smoke|timing) mode=$1 ;;
    *) echo 'usage: sh tools/run_tis_lab.sh smoke|timing' >&2; exit 2 ;;
esac
app="$PWD/target/Hanyeong TIS Lab.app"
out=$(mktemp -d /private/tmp/tis-lab.XXXXXXXX)
echo "$out"
date
uptime
./target/tis-observer > "$out/$mode.csv.times" &
open -n -W --stdout "$out/$mode.csv" --stderr "$out/error.log" "$app" --args "--$mode" &
job=$!
sleep 0.4
if pgrep -x TISLab >/dev/null; then open "$app"; fi
wait "$job" || test -s "$out/$mode.csv"
cat "$out/$mode.csv"
uptime
date
grep -q '^DONE completed=1 restored=1 ' "$out/$mode.csv"
python3 tools/tis_report.py "$out/$mode.csv"
