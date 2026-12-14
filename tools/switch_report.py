"""Join a completed Switch Lab ABBA run to a second process's TIS observations."""
import csv
import math
from pathlib import Path
from statistics import median
import sys


def summarize(values):
    ordered = sorted(values)
    if not ordered:
        return "no samples"
    return f"{median(ordered):.4f} / {ordered[math.ceil(.95*len(ordered))-1]:.4f}"


def report(path):
    lines = path.read_text().splitlines()
    if not lines or lines[-1] != 'DONE completed=1 restored=1':
        raise ValueError("incomplete trial or source not restored")
    rows = list(csv.DictReader(line for line in lines if line.startswith(('columns,', 'ROW,'))))
    if ''.join(row['path'] for row in rows) != ''.join(p * 12 for p in 'ABBA'):
        raise ValueError("expected 48 trials in ABBA order")
    changes = []
    with Path(str(path) + '.times').open() as stream:
        for label, lang, before, after in csv.reader(stream):
            if label != 'SOURCE':
                raise ValueError("unrecognized observation")
            changes.append((int(lang), int(before), int(after)))
    for mode in 'AB':
        group = [r for r in rows if r['path'] == mode]
        seen, poll = [], []
        for row in group:
            start = int(row['syntheticStart'])
            events = [(lang, a, b) for lang, a, b in changes if start <= b < start+550_000_000]
            if len(events) != 1 or events[0][0] != 1-int(row['from']):
                continue
            _, a, b = events[0]
            seen.append((b-start)/1e6)
            poll.append((b-a)/1e6)
        print(f"{mode}: {sum(int(r['switchOK']) for r in group)}/{len(group)} app, "
              f"{len(seen)}/{len(group)} independent, "
              f"{sum(int(r['reentry']) for r in group)} reentries")
        print("median / p95")
        print("  pulse us       ", summarize([float(r['post'])*1000 for r in group]))
        print("  app ms         ", summarize([float(r['selected']) for r in group]))
        print("  independent ms ", summarize(seen))
        print("  poll gap ms    ", summarize(poll))


if __name__ == '__main__':
    if len(sys.argv) != 2:
        sys.exit("usage: python3 tools/switch_report.py PATH/compare.csv")
    report(Path(sys.argv[1]))
