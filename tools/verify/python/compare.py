"""Compare formula equinoxes/new moons with DE440, and dates with the official table, 172-221 BE.

Usage: python -I compare.py <out dir> <de440.tsv from ref.py> <bahai-org-dates-172-221.tsv>
"""
import bisect
import csv
import sys
from datetime import date, timedelta

out, refpath, offpath = sys.argv[1:4]
S = 86400.0


def rows(p):
    with open(p) as f:
        return list(csv.DictReader(f, delimiter="\t"))


dt = [(float(r["tt_jd"]), float(r["delta_t_s"])) for r in rows(f"{out}/deltat.tsv")]
dtx = [a for a, _ in dt]


def delta_t(tt):
    i = bisect.bisect_right(dtx, tt) - 1
    (x0, y0), (x1, y1) = dt[i], dt[i + 1]
    return y0 + (y1 - y0) * (tt - x0) / (x1 - x0)


def ut(tt):
    return tt - delta_t(tt) / S


eq = {int(r["year"]): float(r["tt"]) for r in rows(f"{out}/equinox_ce.tsv")}
nm = sorted(float(r["tt"]) for r in rows(f"{out}/newmoon_ce.tsv"))
ss = {date.fromisoformat(r["date"]): float(r["ut_jd"]) for r in rows(f"{out}/sunset_sp.tsv")}
ref = rows(refpath)
ref_eq = {int(r["utc"][:4]): float(r["tt_jd"]) for r in ref if r["kind"] == "equinox"}
ref_nm = sorted(float(r["tt_jd"]) for r in ref if r["kind"] == "newmoon")
official = {int(r["year"]): r for r in rows(offpath)}


def stats(name, d):
    a = sorted(abs(x) for x in d)
    n = len(a)
    print(f"{name}: n={n} max|d|={a[-1]:.3f}s median|d|={a[n // 2]:.3f}s 95%|d|={a[int(0.95 * n)]:.3f}s "
          f"mean d={sum(d) / n:+.3f}s min d={min(d):+.3f}s max d={max(d):+.3f}s")


# Time differences (formula - DE440), TT, seconds.
d_eq = [(eq[y] - ref_eq[y]) * S for y in range(2015, 2065)]
stats("equinox 2015-2064", d_eq)
used = []
d_nm = []
for m in nm:
    if m < ref_eq[2015] - 30 or m > ut(eq[2064]) + 300:
        continue
    j = min(ref_nm, key=lambda r: abs(r - m))
    d_nm.append((m - j) * S)
stats("new moon Mar 2015-Jan 2065", d_nm)
print("worst equinox years:", sorted(range(2015, 2065), key=lambda y: -abs(d_eq[y - 2015]))[:3])


def badi_day(t):
    """Gregorian date D whose Badi day (sunset D-1, sunset D] contains UT moment t; margin to nearer sunset (s)."""
    d = date(2000, 1, 1) + timedelta(days=int(t + 0.5 - 2451544.5)) - timedelta(days=1)
    while not (ss[d - timedelta(days=1)] < t <= ss[d]):
        d += timedelta(days=1)
    return d, min(t - ss[d - timedelta(days=1)], ss[d] - t) * S


def run(eq_tt, moons_tt, label):
    moons = [ut(m) for m in moons_tt]
    mism = []
    for be in range(172, 222):
        y = be + 1843
        nr, m_nr = badi_day(ut(eq_tt[y]))
        end = ss[nr]
        m8 = [m for m in moons if m > end][7]
        dm, m_m8 = badi_day(m8)
        o = official[be]
        got = {"naw_ruz": nr, "birth_bab": dm + timedelta(days=1), "birth_bahaullah": dm + timedelta(days=2)}
        for k, v in got.items():
            if v.isoformat() != o[k]:
                mism.append(f"{k} {be} ({y}): got {v}, official {o[k]}")
        if y == 2026:
            print(f"[{label}] 2026: Naw-Rúz {nr}, equinox-to-nearest-sunset margin {m_nr:.1f}s "
                  f"(equinox UT {ut(eq_tt[y]):.8f}, sunset {ss[nr - timedelta(days=1)]:.8f} / {ss[nr]:.8f}); "
                  f"8th new moon margin {m_m8:.0f}s")
    print(f"[{label}] mismatches: {len(mism)}")
    for m in mism:
        print("   ", m)


run(eq, nm, "formula")
run(ref_eq, ref_nm, "DE440 times, same sunsets")
