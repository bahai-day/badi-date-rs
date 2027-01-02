# How the dates are computed and checked

This page shows how the crate follows the
[rule for Naw-Rúz and the Twin Holy Birthdays](crate::guide::calendar#how-the-dates-are-set),
so that anyone can check the results.

## The rule in practice

**Naw-Rúz.** In 2026 the equinox is at 14:45:57 Coordinated Universal Time
(UTC) on 20 March, and the sun
sets at [`Location::TEHRAN`](crate::Location::TEHRAN) at 14:45:56 UTC (both
times rounded to the nearest second). The equinox comes after sunset, so
Naw-Rúz 183 is the Badí‘ day that begins at that sunset, listed as 21 March
2026. The World Centre table gives the same date.

**The Twin Holy Birthdays.** The new moon of March 2015 falls on 20 March,
19 ‘Alá’ 171, though the Islamic month may begin on 21 March.[^secretariat]
New moons are counted from the sunset that ends Naw-Rúz.

## How the crate computes them

The Universal House of Justice's letter of 10 July 2014 calls for
"astronomical computations from reliable sources".[^uhj] The dates are
computed once and kept in the crate as a table, one entry for each of years
172–1155 Bahá’í Era (BE): the day in March of Naw-Rúz and the Badí‘ day of the year
(Naw-Rúz is day 1) of the Birth of the Báb (Naw-Rúz 1156 too, which ends
1155 BE). Everything else follows: the Birth of Bahá’u’lláh is the next day,
and Ayyám-i-Há fills the days up to the next Naw-Rúz. Reading the table takes
nanoseconds; at run time the crate computes only local solar times for a
`Location` (sunset, sunrise, solar noon and solar midnight). Before 172 BE
fixed dates apply, with no table.

The tool `tools/year-table`, in the crate's repository, generates the table,
and anyone can run it to reproduce it. It uses published astronomical
theories, through existing crates:

| Quantity | Theory | Crate |
|----------|--------|-------|
| Position of the Sun | VSOP2013, Paris Observatory[^vsop2013] | `celestial-ephemeris` |
| Position of the Moon | ELP/MPP02, Paris Observatory[^elpmpp02] | `celestial-ephemeris` |
| Earth's axis (precession, nutation) and aberration | International Astronomical Union (IAU) 2006/2000A, from the IAU Standards of Fundamental Astronomy (SOFA) library[^sofa] | `sofars` |
| Earth's slowing spin (ΔT) | measured values to mid-2026, then Agnew's forecast[^agnew] | `solar-positioning` |
| Sunset in Ṭihrán | as `Location::real_sunset` | `solar-positioning` |

The Sun and Moon come from the Paris Observatory because its formulas cover
every year of the table, to March 2999. DE440 from the National Aeronautics and Space Administration's Jet Propulsion
Laboratory (NASA JPL) ends in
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

[^secretariat]: The Universal House of Justice, Department of the
    Secretariat, letter to an individual, 24 November 2014,
    <https://bahai-library.com/pdf/uhj/uhj_twin_birthdays_update.pdf>.

[^uhj]: The Universal House of Justice, letter to the Bahá’ís of the World,
    10 July 2014,
    <https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1>.

[^vsop2013]: J.-L. Simon, G. Francou, A. Fienga and H. Manche, "New analytical
    planetary theories VSOP2013 and TOP2013", *Astronomy & Astrophysics* 557,
    A49 (2013), <https://doi.org/10.1051/0004-6361/201321843>. Files:
    <https://ftp.imcce.fr/pub/ephem/planets/vsop2013/solution/>,
    retrieved 2026-12-15.

[^elpmpp02]: J. Chapront and G. Francou, ELP/MPP02, *Astronomy &
    Astrophysics* 404, 735 (2003). Files and the authors' note "Lunar
    solution ELP, version ELP/MPP02" (Paris Observatory, SYRTE, 2002):
    <ftp://polac.obspm.fr/pub/2_lunar_solutions/2_elpmpp02/>,
    retrieved 2026-12-15.

[^sofa]: International Astronomical Union, Standards of Fundamental Astronomy
    (SOFA), <https://www.iausofa.org/>, retrieved 2026-12-15.

[^agnew]: D. C. Agnew, "The future(s) of UT1: a geophysical discussion",
    *Metrologia* 63, 015010 (2026), <https://doi.org/10.1088/1681-7575/ae449f>,
    retrieved 2026-12-15.

[^de440]: NASA Jet Propulsion Laboratory, "Export Information",
    <https://ssd.jpl.nasa.gov/planets/eph_export.html>, retrieved 2026-12-15.

[^delta-t]: `solar-positioning`, module `delta_t`: Espenak and Meeus, with
    Espenak's 2014 update; from 2015, a fit to IERS observations through
    mid-2026, then to the median of Agnew's (2026) simulations,
    <https://docs.rs/solar-positioning/0.8.0/solar_positioning/delta_t/>,
    retrieved 2026-12-15.

[^noda]: Noda Time, `src/NodaTime/Calendars/BadiYearMonthDayCalculator.cs`,
    <https://github.com/nodatime/nodatime>, retrieved 2026-12-16.

[^glittle]: Glen Little, Badí‘ Calendar browser extension,
    `public/holyDays.js`, <https://github.com/glittle/badi-chrome-ext>,
    retrieved 2026-12-16.

[^lessan]: Lessan Vaezi, `bahai_date` (Ruby), <https://github.com/lessan/bahai-date>;
    bahaidate.today, "Table of dates", archived 3 May 2015,
    <https://web.archive.org/web/20150503231522/http://www.bahaidate.today:80/table-of-dates>,
    both retrieved 2026-12-16.

[^fifty-years]: The Universal House of Justice, Department of the
    Secretariat, letter to all National Spiritual Assemblies,
    11 December 2014, in *Messages from the Universal House of Justice
    2001–2022*, no. 236,
    <https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/muhj-2001-2022/muhj-2001-2022.pdf#page=572>.
