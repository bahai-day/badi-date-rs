# Year table

Generates badi-date's year table, `src/year_table.rs`: for each year
172–1155 BE, the day in March of Naw-Rúz and the day of the year of the Birth
of the Báb, and Naw-Rúz 1156. The rule, the method and how the results were
checked are below.

- `src/astronomy.rs`: the March equinox and new moons.
- Sunset in Ṭihrán: the library's own `Location::real_sunset`.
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
with Noda Time's table for 172–1000 BE. The library's own tests check the
year table against the World Centre table
(`matches_official_dates_172_to_221` in `src/bahai_holy_day.rs`).

## The rule

**Naw-Rúz** is the Badí‘ day, in Ṭihrán, in which the March equinox occurs:

- If the equinox comes before sunset in Ṭihrán, even by a second, Naw-Rúz is
  the day that ends at that sunset.
- If it comes at or after sunset, Naw-Rúz is the day that begins at that
  sunset.

This is Bahá’u’lláh's rule, as the letter quotes it: Naw-Rúz falls on the day
the sun enters Aries, "even should this occur no more than one minute before
sunset."[^uhj]

Example: in 2026 the equinox is at 14:45:57 Universal Time on 20 March, and
the sun sets in Ṭihrán at 14:45:56. The equinox comes after sunset, so
Naw-Rúz 183 is the day that begins at that sunset, listed as 21 March 2026.
The World Centre table gives the same date.

**The Twin Holy Birthdays** are the two days that follow the Badí‘ day, in
Ṭihrán, in which the eighth new moon after Naw-Rúz occurs.[^uhj] The new moon
is the Moon's conjunction with the Sun, its dark phase, not the first crescent
that starts an Islamic month: the new moon of March 2015 falls on 20 March,
19 ‘Alá’ 171, though the Islamic month may begin on 21 March.[^secretariat]
New moons are counted from the sunset that ends Naw-Rúz.

## How the crate computes them

The letter calls for "astronomical computations from reliable sources".[^uhj]
The dates are computed once and kept in the crate as a table, one entry per
year for 172–1155 BE: the day in March of Naw-Rúz and the Badí‘ day of the
year (Naw-Rúz is day 1) of the Birth of the Báb (Naw-Rúz 1156 too, which ends
1155 BE). Everything else follows: the Birth of Bahá’u’lláh is the next day,
and Ayyám-i-Há fills the days up to the next Naw-Rúz. Reading the table takes
nanoseconds; the only astronomy the crate does as it runs is sunset at the
coordinates. Before 172 BE fixed dates apply (`src/badi_year.rs`), with no
table.

This tool generates the table, and anyone can run it to reproduce it. It uses
published astronomical theories, through existing crates:

| Quantity | Theory | Crate |
|----------|--------|-------|
| Position of the Sun | VSOP2013, Paris Observatory[^vsop2013] | `celestial-ephemeris` |
| Position of the Moon | ELP/MPP02, Paris Observatory[^elpmpp02] | `celestial-ephemeris` |
| Earth's axis (precession, nutation) and aberration | IAU 2006/2000A, from the IAU's SOFA library[^sofa] | `sofars` |
| Earth's slowing spin (ΔT) | measured values to mid-2026, then Agnew's forecast[^agnew] | `solar-positioning` |
| Sunset in Ṭihrán | as `Location::real_sunset` | `solar-positioning` |

The Sun and Moon come from the Paris Observatory because its formulas cover
every year of the table, to March 2999. NASA JPL's DE440 ends in
January 2650.[^de440] The two sources agree: from 1950 to 2060, the Moon's
longitude in ELP/MPP02 is within 0.06″ of JPL's DE405, about a tenth of a
second in the time of a new moon.[^elpmpp02]

The theories run on steady atomic time. Sunset follows the turning of the
Earth, which is slowing: in 2026 it is 69 s behind atomic time, and the gap
grows. ΔT converts between the two.[^delta-t] When `solar-positioning`
updates its forecast, the table is generated again.

## How it was checked

- Against the World Centre table: Naw-Rúz, the Birth of the Báb and the Birth
  of Bahá’u’lláh for 172–221 BE, 150 dates. All agree.
- Against other libraries, 172–1000 BE: Naw-Rúz agrees in every year with
  Noda Time's Badí‘ table.[^noda] Its Naw-Rúz dates are the same as in Glen
  Little's Badí‘ calendar tools,[^glittle] whose code says they came from the
  World Centre's table and bahaidate.today; that site said it was generated
  by Lessan Vaezi's `bahai_date`,[^lessan] with the formulas in Meeus's
  *Astronomical Algorithms*. Glen Little's Birth of the Báb agrees except in
  769 and 841 BE: there the eighth new moon falls about a minute before
  sunset in Ṭihrán, and the two forecasts of ΔT differ by 4–6 minutes,
  which puts it on either side.

## The World Centre's source

The dates in the World Centre table "are derived from data provided by Her
Majesty’s Nautical Almanac Office in the United Kingdom. The point of
reference for Ṭihrán is taken from the World Geodetic System
1984".[^fifty-years]

[^uhj]: The Universal House of Justice, letter to the Bahá’ís of the World,
    10 July 2014,
    <https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1>.

[^secretariat]: The Universal House of Justice, Department of the
    Secretariat, letter to an individual, 24 November 2014,
    `docs/sources/2014-11-24-secretariat-to-individual-twin-birthdays-new-moon.pdf`.

[^vsop2013]: J.-L. Simon, G. Francou, A. Fienga and H. Manche, "New analytical
    planetary theories VSOP2013 and TOP2013", *Astronomy & Astrophysics* 557,
    A49 (2013), <https://doi.org/10.1051/0004-6361/201321843>. Files:
    <https://ftp.imcce.fr/pub/ephem/planets/vsop2013/solution/>.

[^elpmpp02]: J. Chapront and G. Francou, ELP/MPP02, *Astronomy &
    Astrophysics* 404, 735 (2003). Files and the authors' note "Lunar
    solution ELP, version ELP/MPP02" (Paris Observatory, SYRTE, 2002):
    <ftp://polac.obspm.fr/pub/2_lunar_solutions/2_elpmpp02/>.

[^sofa]: International Astronomical Union, Standards of Fundamental Astronomy
    (SOFA), <https://www.iausofa.org/>.

[^agnew]: D. C. Agnew, "The future(s) of UT1: a geophysical discussion",
    *Metrologia* 63, 015010 (2026), <https://doi.org/10.1088/1681-7575/ae449f>.

[^de440]: NASA Jet Propulsion Laboratory, "Export Information",
    <https://ssd.jpl.nasa.gov/planets/eph_export.html>, retrieved 2026-12-15.

[^delta-t]: `solar-positioning`, module `delta_t`: Espenak and Meeus, with
    Espenak's 2014 update; from 2015, a fit to IERS observations through
    mid-2026, then to the median of Agnew's (2026) simulations,
    <https://docs.rs/solar-positioning/0.8.0/solar_positioning/delta_t/>.

[^noda]: Noda Time, `src/NodaTime/Calendars/BadiYearMonthDayCalculator.cs`,
    <https://github.com/nodatime/nodatime>.

[^glittle]: Glen Little, Badí‘ Calendar browser extension,
    `public/holyDays.js`, <https://github.com/glittle/badi-chrome-ext>.

[^lessan]: Lessan Vaezi, `bahai_date` (Ruby), <https://github.com/lessan/bahai-date>;
    bahaidate.today, "Table of dates", archived 3 May 2015,
    <https://web.archive.org/web/20150503231522/http://www.bahaidate.today:80/table-of-dates>.

[^fifty-years]: The Universal House of Justice, Department of the
    Secretariat, letter to all National Spiritual Assemblies,
    11 December 2014,
    `docs/sources/2014-12-11-secretariat-to-nsas-50-year-table.pdf`.
