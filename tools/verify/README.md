# Verify the astronomy

Code to repeat the checks behind badi-date's dates for Naw-Rúz and the Twin
Holy Birthdays. The method and the results are in "Naw-Rúz and the Twin Holy
Birthdays" in [`docs/design.md`](../../docs/design.md).

Two checks:

- `check_table.sh`: the formulas against the World Centre table, 172–221 BE
  (150 dates), first with Skyfield's ΔT and then with the crate's. Also lists
  the closest calls.
- `check_full.sh`: the formulas' March equinoxes and new moons against NASA
  JPL's DE440 ephemeris, every year 1850–2149.

The Rust code (`src/`) computes the formulas with the same crates badi-date
uses. The Python code (`python/`) computes the reference times from DE440 with
Skyfield, a separate, widely used astronomy library.

## Setup

1. Rust (any recent stable) and Python 3.

2. In this folder:

   ```sh
   python3 -m venv .venv
   .venv/bin/pip install -r python/requirements.txt
   curl -O https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp
   ```

   `de440s.bsp` is 31 MB and covers 1849–2150. To keep it or Python
   elsewhere, set `DE440S` and `PYTHON` to their paths.

## Run

```sh
./check_table.sh
./check_full.sh          # or: ./check_full.sh 2015 2064
```

Output goes to `out/`.
