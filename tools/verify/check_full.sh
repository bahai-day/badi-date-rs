#!/bin/sh
# Check the formulas' March equinoxes and new moons against JPL DE440s for
# every year it covers (1850-2149). Both sides are in TT, so Delta T plays no
# part. Prints the differences in seconds.
# Usage: ./check_full.sh [first year] [last year]
set -eu
cd "$(dirname "$0")"
FIRST="${1:-1850}"
LAST="${2:-2149}"
BSP="${DE440S:-de440s.bsp}"
PY="${PYTHON:-.venv/bin/python}"
mkdir -p out
cargo run --quiet --bin sweep -- "$FIRST" "$LAST" "out/sweep_${FIRST}_${LAST}.tsv"
"$PY" -I python/check_full.py "$BSP" "out/sweep_${FIRST}_${LAST}.tsv" "$FIRST" "$LAST" \
  | tee "out/check_${FIRST}_${LAST}.txt"
