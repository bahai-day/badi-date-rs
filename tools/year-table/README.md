# Year table

Generates badi-date's year table, `src/year_table.rs`: for each year
172–1155 BE, the day in March of Naw-Rúz and the day of the year of the Birth
of the Báb, and Naw-Rúz 1156. The rule, the astronomical theories and the
crates that compute them, and how the results were checked are in "Naw-Rúz
and the Twin Holy Birthdays" in [`docs/design.md`](../../docs/design.md).

- `src/astronomy.rs`: the March equinox and new moons.
- Sunset in Ṭihrán: the library's own `Location::sunset`.
- `src/lib.rs`: the dates for each year, and the table as Rust source.
- `noda-time.txt`: Noda Time's Badí‘ table, copied from its source, for the
  comparison below.

## Run

Needs Rust (any recent stable). In this folder:

```sh
cargo run      # writes ../../src/year_table.rs (about 6 s)
cargo test     # checks it
```

`cargo test` checks that the committed table is exactly what the astronomy
gives for every year, and that its Naw-Rúz dates, and so Ayyám-i-Há, agree
with Noda Time's table for 172–1000 BE. The World Centre table is checked by
the library's own tests (`matches_official_dates_172_to_221` in
`src/bahai_holy_day.rs`).
