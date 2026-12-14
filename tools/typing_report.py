"""Summarize paired Typing Lab runs. Times are independent per-row intervals."""
import math
from pathlib import Path
from statistics import median
import sys


METRICS = ("gap_ms", "delivery_ms", "client_ms", "letter_ms", "total_ms")
CHECKS = ("sourceOK", "firstSeen", "firstOK", "finalOK")


def fields(line):
    return dict(token.split("=", 1) for token in line.split()[1:] if "=" in token)


def parse(lines, route):
    if (len(lines) != 12 or not lines[0].startswith(f"START route={route} listener=")
            or not lines[-1].startswith("DONE ")):
        raise ValueError(f"{route}: expected a single complete run")
    done = fields(lines[-1])
    if (done["controls"], done["trials"], done["sameSource"]) != ("2", "8", "1"):
        raise ValueError(f"{route}: incomplete run or source changed")
    rows = []
    previous = None
    for index, line in enumerate(lines[1:-1]):
        row = fields(line)
        if (not line.startswith("WARM " if index < 2 else "TRIAL ")
                or row["route"] != route or row["target"] not in ("0", "1")
                or row["target"] == previous or any(row[k] not in ("0", "1") for k in CHECKS)):
            raise ValueError(f"{route}: unexpected order or outcome")
        previous = row["target"]
        ok = all(row[k] == "1" for k in CHECKS)
        if index < 2:
            if not ok:
                raise ValueError(f"{route}: warm-up failed")
            continue
        times = [float(row[k]) for k in METRICS]
        if any(not math.isfinite(t) or not (t == -1 or 0 <= t <= 10000) for t in times):
            raise ValueError(f"{route}: invalid time")
        gap, delivery, client, letter, total = times
        for a, b, c in ((delivery, client, letter), (gap, letter, total)):
            if c >= 0 and (min(a, b) < 0 or abs(a + b - c) > 0.000003):
                raise ValueError(f"{route}: inconsistent intervals")
        rows.append((row["target"], ok, times))
    if sum(ok for _, ok, _ in rows) != int(done["correct"]):
        raise ValueError(f"{route}: inconsistent success count")
    return rows


def report(route, rows):
    for target, name in ((None, "all"), ("0", "ABC"), ("1", "KO")):
        group = [(ok, times) for dest, ok, times in rows if target in (None, dest)]
        passed = [times for ok, times in group if ok]
        print(f"{route} {name} correct={len(passed)}/{len(group)}")
        for i, key in enumerate(METRICS):
            xs = [times[i] for times in passed if times[i] >= 0]
            stats = f"median={median(xs):.3f} min={min(xs):.3f} max={max(xs):.3f}" if xs else ""
            print(f"  {key:12} n={len(xs)} {stats}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: python3 tools/typing_report.py F19_LOG IME_LOG")
    try:
        runs = [(route, parse(Path(path).read_text().splitlines(), route))
                for route, path in zip(("f19", "ime"), sys.argv[1:])]
    except (OSError, ValueError, KeyError) as error:
        sys.exit(f"Invalid trial data: {error}")
    for run in runs:
        report(*run)
