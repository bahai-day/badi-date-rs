"""Closest calls 172-221 BE: how far each equinox and 8th new moon is from the nearer Tehran sunset.

Usage: python -I margins.py <out dir>   (equinox_ce.tsv, newmoon_ce.tsv, sunset_sp.tsv, deltat.tsv)
A margin is how many seconds the event could move before its Badi day changed.
"""
import bisect
import csv
import sys
from datetime import date, timedelta

out = sys.argv[1]
S = 86400.0


def rows(p):
    with open(p) as f:
        return list(csv.DictReader(f, delimiter="\t"))


dt = [(float(r["tt_jd"]), float(r["delta_t_s"])) for r in rows(f"{out}/deltat.tsv")]
dtx = [a for a, _ in dt]


def ut(tt):
    i = bisect.bisect_right(dtx, tt) - 1
    (x0, y0), (x1, y1) = dt[i], dt[i + 1]
    return tt - (y0 + (y1 - y0) * (tt - x0) / (x1 - x0)) / S


eq = {int(r["year"]): float(r["tt"]) for r in rows(f"{out}/equinox_ce.tsv")}
moons = [ut(float(r["tt"])) for r in rows(f"{out}/newmoon_ce.tsv")]
ss = {date.fromisoformat(r["date"]): float(r["ut_jd"]) for r in rows(f"{out}/sunset_sp.tsv")}


def badi_day(t):
    d = date(2000, 1, 1) + timedelta(days=int(t + 0.5 - 2451544.5)) - timedelta(days=1)
    while not (ss[d - timedelta(days=1)] < t <= ss[d]):
        d += timedelta(days=1)
    return d, min(t - ss[d - timedelta(days=1)], ss[d] - t) * S


calls = []
for be in range(172, 222):
    y = be + 1843
    nr, m = badi_day(ut(eq[y]))
    calls.append((m, f"Naw-Ruz {be} ({y})"))
    m8 = [x for x in moons if x > ss[nr]][7]
    _, m = badi_day(m8)
    calls.append((m, f"8th new moon {be} ({y})"))
for m, name in sorted(calls)[:8]:
    print(f"{m:9.1f} s  {name}")
