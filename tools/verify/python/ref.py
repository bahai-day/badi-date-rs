"""Reference March equinoxes and new moons from JPL DE440s via Skyfield.

Usage: python -I ref.py <path to de440s.bsp> > de440.tsv
Columns: kind, TT as Julian date, Skyfield's delta T (s), UTC ISO.
"""
import sys

from skyfield import almanac
from skyfield.api import load, load_file

eph = load_file(sys.argv[1])
ts = load.timescale()  # built-in Delta T / leap second tables
t0 = ts.utc(2015, 1, 1)
t1 = ts.utc(2150, 1, 20)  # DE440s ends 2150-01-22

print("kind\ttt_jd\tdelta_t_s\tutc")
t, y = almanac.find_discrete(t0, t1, almanac.seasons(eph))
for ti, yi in zip(t, y):
    if yi == 0:
        print(f"equinox\t{ti.tt:.9f}\t{ti.delta_t:.3f}\t{ti.utc_iso(locations=3)}")
t, y = almanac.find_discrete(t0, t1, almanac.moon_phases(eph))
for ti, yi in zip(t, y):
    if yi == 0:
        print(f"newmoon\t{ti.tt:.9f}\t{ti.delta_t:.3f}\t{ti.utc_iso(locations=3)}")
