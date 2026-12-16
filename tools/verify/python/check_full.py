"""Compare the formulas' March equinoxes and new moons with JPL DE440s, every year in its range.

Usage: python -I check_full.py <de440s.bsp> <formula.tsv from sweep> <first year> <last year>
Both sides are in TT, so Delta T plays no part. Differences are formula minus DE440, in seconds.
"""
import bisect
import csv
import os
import sys
from concurrent.futures import ProcessPoolExecutor

from skyfield import almanac
from skyfield.api import load, load_file

S = 86400.0


def ref_block(job):
    """DE440 March equinoxes {year: tt} and new moons [tt] for years a..b (one worker process)."""
    bsp, a, b = job
    eph = load_file(bsp)
    ts = load.timescale()
    t0, t1 = ts.tt(a, 1, 1), ts.tt(b + 1, 1, 1)
    eqs = {}
    t, y = almanac.find_discrete(t0, t1, almanac.seasons(eph))
    for ti, yi in zip(t, y):
        if yi == 0:
            eqs[ti.tt_calendar()[0]] = ti.tt
    t, y = almanac.find_discrete(t0, t1, almanac.moon_phases(eph))
    return eqs, [ti.tt for ti, yi in zip(t, y) if yi == 0]


def main():
    bsp, formula_path = sys.argv[1:3]
    first, last = int(sys.argv[3]), int(sys.argv[4])
    ts = load.timescale()

    # One block of years per CPU core.
    cores = os.cpu_count() or 1
    per = max(1, -(-(last - first + 1) // cores))
    jobs = [(bsp, a, min(a + per - 1, last)) for a in range(first, last + 1, per)]
    ref_eq, ref_nm = {}, []
    with ProcessPoolExecutor(max_workers=cores) as pool:
        for eqs, nms in pool.map(ref_block, jobs):
            ref_eq.update(eqs)
            ref_nm.extend(nms)
    ref_nm.sort()
    compare(ts, formula_path, first, last, ref_eq, ref_nm)


def compare(ts, formula_path, first, last, ref_eq, ref_nm):
    with open(formula_path) as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    eq = {}
    for r in rows:
        if r["kind"] == "equinox":
            jd = float(r["tt_jd"])
            eq[ts.tt_jd(jd).tt_calendar()[0]] = jd
    nm = sorted(float(r["tt_jd"]) for r in rows if r["kind"] == "newmoon")

    # Equinoxes.
    missing = sorted(set(ref_eq) ^ set(eq))
    d_eq = [(yr, (eq[yr] - ref_eq[yr]) * S) for yr in sorted(set(ref_eq) & set(eq))]

    # New moons: pair each formula new moon with the nearest DE440 one.
    d_nm, unmatched = [], 0
    for m in nm:
        i = bisect.bisect_left(ref_nm, m)
        near = [ref_nm[j] for j in (i - 1, i) if 0 <= j < len(ref_nm)]
        r = min(near, key=lambda x: abs(x - m)) if near else None
        if r is None or abs(r - m) > 0.5:
            unmatched += 1
            continue
        d_nm.append((ts.tt_jd(m).tt_calendar()[0], (m - r) * S))

    print(f"Range {first}-{last}, TT, formula minus DE440s")
    print(f"equinoxes: formula {len(eq)}, DE440 {len(ref_eq)}, years in only one: {missing or 'none'}")
    print(f"new moons: formula {len(nm)}, DE440 {len(ref_nm)}, formula ones with no DE440 match: {unmatched}")
    stats("equinox  all", d_eq)
    stats("new moon all", d_nm)
    for lo in range(first - first % 50, last + 1, 50):
        hi = lo + 49
        stats(f"equinox  {max(lo, first)}-{min(hi, last)}", [p for p in d_eq if lo <= p[0] <= hi])
        stats(f"new moon {max(lo, first)}-{min(hi, last)}", [p for p in d_nm if lo <= p[0] <= hi])


def stats(name, pairs):
    """pairs: list of (year, diff in s)."""
    if not pairs:
        print(f"{name}: none")
        return
    a = sorted(abs(d) for _, d in pairs)
    n = len(a)
    worst = max(pairs, key=lambda p: abs(p[1]))
    print(f"{name}: n={n}  max {a[-1]:.3f} s ({worst[0]})  95% {a[int(0.95 * (n - 1))]:.3f} s  "
          f"median {a[n // 2]:.3f} s  mean {sum(d for _, d in pairs) / n:+.3f} s")


if __name__ == "__main__":
    main()
