"""Shared Delta T table and DE440 Ṭihrán sunsets (Sun's centre 50' below a sea-level horizon).

Usage: python -I de440_extra.py <de440s.bsp> <out dir>
Writes:
  deltat.tsv        tt_jd, delta_t_s (Skyfield's TT-UT1) every day at 0h TT, 2014-12-01 .. 2150-01-20
  sunset_de440.tsv  date (UTC date = Ṭihrán date), ut1_jd
"""
import sys

import numpy as np
from skyfield import almanac
from skyfield.api import load, load_file, wgs84

eph = load_file(sys.argv[1])
out = sys.argv[2]
ts = load.timescale()

t = ts.tt_jd(np.arange(ts.tt(2014, 12, 1).tt, ts.tt(2150, 1, 20).tt, 1.0))
with open(f"{out}/deltat.tsv", "w") as f:
    f.write("tt_jd\tdelta_t_s\n")
    for jd, dt in zip(t.tt, t.delta_t):
        f.write(f"{jd:.1f}\t{dt:.6f}\n")

obs = eph["earth"] + wgs84.latlon(35.6892, 51.3890)
ss, _ = almanac.find_settings(obs, eph["sun"], ts.utc(2014, 12, 1), ts.utc(2150, 1, 20), horizon_degrees=-50.0 / 60.0)
with open(f"{out}/sunset_de440.tsv", "w") as f:
    f.write("date\tut1_jd\n")
    for d, u in zip(ss.utc_strftime("%Y-%m-%d"), ss.ut1):
        f.write(f"{d}\t{u:.10f}\n")
