#!/bin/sh
# Check the formulas against the World Centre table: Naw-Rúz, the Birth of
# the Báb and the Birth of Bahá’u’lláh, 172-221 BE (150 dates). Runs twice:
# with Skyfield's Delta T, then with solar-positioning's (the crate's). Then
# lists the closest calls. Usage: ./check_table.sh
set -eu
cd "$(dirname "$0")"
BSP="${DE440S:-de440s.bsp}"
PY="${PYTHON:-.venv/bin/python}"
TABLE=../../docs/sources/bahai-org-dates-172-221.tsv
mkdir -p out/skyfield out/crate
"$PY" -I python/de440_extra.py "$BSP" out/skyfield
"$PY" -I python/ref.py "$BSP" > out/de440.tsv
cargo run --quiet --bin table -- out/skyfield
echo "== Delta T from Skyfield"
"$PY" -I python/compare.py out/skyfield out/de440.tsv "$TABLE"
cargo run --quiet --bin deltat_sp -- out/skyfield/deltat.tsv out/crate/deltat.tsv
cargo run --quiet --bin table -- out/crate
echo "== Delta T from solar-positioning (the crate's)"
"$PY" -I python/compare.py out/crate out/de440.tsv "$TABLE"
echo "== Closest calls, crate's Delta T"
"$PY" -I python/margins.py out/crate
