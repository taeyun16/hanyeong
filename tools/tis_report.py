"""Read a completed TIS Lab run and its independent process trace."""
import csv
from pathlib import Path
import sys
from statistics import median
from math import ceil


def dist(values):
    values = sorted(v for v in values if v >= 0)
    if not values:
        return "unavailable"
    return " / ".join(f"{v:.4f}" for v in (
        median(values), values[ceil(.95 * len(values)) - 1], values[-1]))


def read(path):
    lines = path.read_text().splitlines()
    if not lines or not lines[-1].startswith("DONE completed=1 restored=1 "):
        raise ValueError("Run incomplete or initial language not restored")
    if "mode=--letters" in lines[0]:
        raise ValueError("Timing runs only")
    rows = list(csv.DictReader(s for s in lines if s.startswith(("type,", "ROW,"))))
    schedule = "FFDD" if "mode=--smoke" in lines[0] else "".join(k * 12 for k in "DFFD")
    if "".join(row["path"] for row in rows) != schedule:
        raise ValueError("Unexpected trial order")
    with Path(str(path) + ".times").open() as file:
        changes = []
        for label, lang, lo, hi in csv.reader(file):
            if label != "SOURCE":
                raise ValueError("Invalid trace")
            changes.append((int(lang), int(lo), int(hi)))
    for row in rows:
        start = int(row["start"])
        events = [(lang, lo, hi) for lang, lo, hi in changes if start <= hi < start + 550_000_000]
        if len(events) == 1 and events[0][0] == 1-int(row["from"]):
            _, lo, hi = events[0]
            row["external"] = (hi-start)/1e6
            row["interval"] = (hi-lo)/1e6
            row["api_to_external"] = (hi-start)/1e6 - float(row["dispatch"])
        row["api_to_app"] = float(row["app"])-float(row["dispatch"])
    return rows


def report(rows):
    for route in "DF":
        items = [r for r in rows if r["path"] == route]
        print(route, len(items), "requests, status=0, immediate, app, external, reverts:",
              sum(int(r["status"]) == 0 for r in items),
              sum(int(r["immediate"]) for r in items), sum(int(r["ok"]) for r in items),
              sum("external" in r for r in items), sum(int(r["reverted"]) for r in items))
        print("ms: median / p95 / max")
        for field in ("dispatch", "api", "app", "context", "external", "interval",
                      "api_to_app", "api_to_external"):
            print(field, dist(float(r[field]) for r in items if field in r))
        for source in ("0", "1"):
            group = [r for r in items if r["from"] == source]
            print("from", source, "n", len(group), "app", dist(float(r["app"]) for r in group),
                  "external", dist(r["external"] for r in group if "external" in r))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: python3 tools/tis_report.py PATH/timing.csv")
    report(read(Path(sys.argv[1])))
