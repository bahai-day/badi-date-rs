# Dates, times and locations

How badi-date represents Badí' dates and times, and how it handles every case.
Status: design for 0.3.0, not yet implemented. Undecided points are under
"Open questions".

## Principles

- Complete input gives a known result. Incomplete input (such as coordinates
  approximated from a time zone) gives a result marked as approximate, never one
  that looks known. Invalid input returns an error.
- Precision matches accuracy: no claims finer than the inputs justify.
- Follow what other Badí' calendar libraries do, unless there is an explicit
  reason to differ, such as more precision or what Rust's types make possible.

## What the calendar fixes

The rules come from the Universal House of Justice's letter of 10 July
2014.[^uhj] Its words are quoted in [`docs/README.md`](README.md).

- A Badí' day begins at sunset and ends at the next sunset.
- Naw-Rúz and the Twin Holy Birthdays are set for the whole world, with Ṭihrán
  as the point of reference. So a Badí' **date** is the same everywhere. Only
  the clock times at which it begins and ends depend on the place.
- bahai.org lists each Badí' date by the Gregorian day it ends on; it began at
  sunset the evening before ([`docs/README.md`](README.md)). The crate does
  the same.

## Naw-Rúz and the Twin Holy Birthdays

### The rule

**Naw-Rúz** is the Badí' day, in Ṭihrán, in which the March equinox occurs:

- If the equinox comes before sunset in Ṭihrán, even by a second, Naw-Rúz is
  the day that ends at that sunset.
- If it comes at or after sunset, Naw-Rúz is the day that begins at that
  sunset.

This is Bahá'u'lláh's rule, as the letter quotes it: Naw-Rúz falls on the day
the sun enters Aries, "even should this occur no more than one minute before
sunset."[^uhj]

Example: in 2026 the equinox is at 14:45:57 Universal Time on 20 March, and
the sun sets in Ṭihrán at 14:45:56. The equinox comes after sunset, so Naw-Rúz 183 is
the day that begins at that sunset, listed as 21 March 2026. The World Centre
table gives the same date. `tools/verify/check_table.sh` reproduces this.

**The Twin Holy Birthdays** are the two days that follow the Badí' day, in
Ṭihrán, in which the eighth new moon after Naw-Rúz occurs.[^uhj] New moons are
counted from the sunset that ends Naw-Rúz, so a new moon during Naw-Rúz itself
is not counted. The table settles this. In 2034 a new moon falls at 10:15
Universal Time on 20 March, during Naw-Rúz 191. Counting from the end of
Naw-Rúz gives the table's 12 and 13 November; counting that new moon would
give dates a month earlier. 2053 is the same: a new moon at 07:12 on
20 March, during Naw-Rúz 210, and the table's 11 and 12 November. New-moon
times are from JPL's DE440, as `tools/verify/` computes them.

### How the crate computes them

The letter calls for "astronomical computations from reliable sources".[^uhj]
The crate uses published astronomical theories, through existing crates:

| Quantity | Theory | Crate |
|----------|--------|-------|
| Position of the Sun | VSOP2013, Paris Observatory[^vsop2013] | `celestial-ephemeris` |
| Position of the Moon | ELP/MPP02, Paris Observatory[^elpmpp02] | `celestial-ephemeris` |
| Earth's axis (precession, nutation) and aberration | IAU 2006/2000A, from the IAU's SOFA library[^sofa] | `sofars` |
| Earth's slowing spin (ΔT) | measured values to mid-2026, then Agnew's forecast[^agnew] | `solar-positioning` |
| Sunset in Ṭihrán | as in "When a day begins" | `solar-positioning` |

The theories run on steady atomic time. Sunset follows the turning of the
Earth, which is slowing: in 2026 it is 69 s behind atomic time, and the gap
grows. ΔT converts between the two.[^delta-t] When `solar-positioning` updates its forecast, the crate updates
too.

### How it was checked

- Against the World Centre table: Naw-Rúz, the Birth of the Báb and the Birth
  of Bahá'u'lláh for 172–221 BE, 150 dates. All agree.
- Against NASA JPL's DE440 ephemeris,[^de440] for every year 1850–2149:
  equinoxes within 0.14 s, new moons within 0.06 s.

Anyone can repeat both checks with the code and instructions in [`tools/verify/`](../tools/verify/README.md).

### Independence

This is an independent investigation. We have found no published statement
of the World Centre's method. The World Centre did not prescribe these
formulas and does not sponsor or endorse this crate. The formulas agree with
its table; that does not mean the World Centre used them.

## Types

The types mirror chrono's, so anyone who knows chrono knows what each holds.
"Naive" means no place is attached. No type holds optional coordinates.

| badi-date           | Holds                                     | Like chrono's   |
|---------------------|-------------------------------------------|-----------------|
| `NaiveBadiDate`     | a Badí' date                              | `NaiveDate`     |
| `NaiveBadiDateTime` | a Badí' date and a clock time             | `NaiveDateTime` |
| `BadiDateTime`      | one moment, at a place (`Coordinates`)    | `DateTime<Tz>`  |
| `Coordinates`       | a place: latitude and longitude (WGS-84)  |                 |

- Years are `u16`, so they can reach 1155 BE ("Supported range").
- Clock times are chrono's `NaiveTime`. Noon is noon in both calendars.
- There is no "date with a place" type. A date needs no place, and a moment
  needs a time. chrono deprecated its `Date<Tz>` for the same reason.
- Holy Days, Feasts, the Fast and Ayyám-i-Há are methods on `NaiveBadiDate`.
  They need no place.

Which to use:

- A real moment (now, a time from a database): `BadiDateTime`. It never loses
  anything, and its arithmetic is exact.
- A date (a calendar, a Holy Day): `NaiveBadiDate`.
- A clock time announced on a date ("noon on 17 Raḥmat"): `NaiveBadiDateTime`.

## Place and time zone

- **Coordinates are the place.** They decide when each Badí' day begins there.
- **A time zone is a clock.** It shows a moment, and reads a clock time someone
  gives ("7 pm on 1 Jamál"). Showing a moment on another clock never changes
  the place.
- They are kept separate; no type bundles them. They are two facts, a bundle
  could hold a zone that does not match its coordinates, and changing the
  display would look like changing the place.
- A `BadiDateTime` needs a moment and coordinates. The moment is a chrono
  `DateTime<Tz>`, so its zone comes with it.
- Coordinates are required: known, or approximate. There is no
  coordinate-free mode and no special value such as 0, 0 (a real place in the
  Gulf of Guinea). If a coordinate-free mode is ever needed, it is an explicit,
  named choice in the type.
- A Gregorian calendar day needs no place: it maps to a `NaiveBadiDate`.

| Constructor                              | Coordinates | Errors |
|------------------------------------------|-------------|--------|
| `Coordinates::new(latitude, longitude)`  | as given    | `LatitudeInvalid` outside −90…90, `LongitudeInvalid` outside −180…180 (NaN and infinity included) |
| `Coordinates::approximate(latitude, longitude)` | as given; approximate (such as a phone's approximate location) | as `Coordinates::new` |
| `Coordinates::approximate_from_time_zone(tz)` | the zone's main city, from IANA's `zone1970.tab`;[^iana] approximate | `TimeZoneHasNoLocation` for zones with no place |

`is_approximate()` is `true` for coordinates from a time zone or marked
approximate, and `false` otherwise. `.approximate()` marks existing
coordinates as approximate.

| Who                             | Has                                   | Uses |
|---------------------------------|---------------------------------------|------|
| Calendar page, Holy Day list    | nothing                               | `NaiveBadiDate` only |
| App with location on            | coordinates and the device's zone     | known coordinates |
| App with location off, web page | the device's or browser's zone        | coordinates approximated from the zone |
| Server that knows only UTC      | nothing usable                        | an error; ask the user for a zone or a place |
| Virtual Feast in another city   | that city                             | its coordinates, or approximate ones from its zone; show the moment on your own clock with chrono's `with_timezone` |
| Ship, polar station             | position and the clock it keeps (such as `Etc/GMT+7`) | known coordinates |

`Coordinates::TEHRAN` is 35.6892 N, 51.3890 E (its zone is chrono-tz's
`Asia::Tehran`). Ṭihrán decides on which day Naw-Rúz and the Twin Holy
Birthdays fall, for the whole world. It is not a world
clock: each day still begins at local sunset.

Time zones with no place (tz 2025b, in chrono-tz 0.10.4): `Etc/UTC`,
`Etc/GMT` and their other names (`UTC`, `UCT`, `Universal`, `Zulu`, `GMT`,
`GMT0`, `GMT+0`, `GMT-0`, `Greenwich`, and `Etc/` forms), and the 26 fixed
offsets `Etc/GMT-14` to `Etc/GMT+12`. `Greenwich` is UTC, not London. A UTC
time zone with no coordinates is most often server time passed by mistake.
Old short names such as `EST` and `MST7MDT` name city zones, so they work.

## When a day begins

A Badí' day begins at sunset at the coordinates. Sunset is as the US Naval
Observatory defines it: the Sun's centre 50′ below a sea-level
horizon.[^usno] Sunset times are not rounded. There is no elevation option. Computed with the
`solar-positioning` crate.[^solar-positioning]
It begins at 18:00 instead above 66° north or south, and on days when the sun
does not set or does not rise. That 18:00 is on the clock of the time zone
passed in: clocks are used there because often there is no sunset to go by.

The Kitáb-i-Aqdas says that "in regions where the days and nights grow long",
times are "gauged by clocks".[^aqdas-10] This means "territories situated in
the extreme north or south", and "applies also to
fasting".[^aqdas-note-17][^synopsis]
No official source gives a latitude or a clock time; 66° and 18:00 are the
crate's choices.

## Conversions

| From                            | To                                  | Needs                     | Result |
|---------------------------------|-------------------------------------|---------------------------|--------|
| `NaiveBadiDate`                 | Gregorian `NaiveDate`               | nothing                   | the Gregorian day the Badí' date ends on |
| Gregorian `NaiveDate`           | `NaiveBadiDate`                     | nothing                   | the Badí' date that ends on that day |
| `NaiveBadiDate` + `NaiveTime`   | `NaiveBadiDateTime`                 | nothing                   | always |
| `NaiveBadiDate`                 | start, end                          | coordinates, a time zone  | the `BadiDateTime` of the sunset that begins or ends it, on that zone's clock |
| `NaiveBadiDateTime`             | `BadiDateTime`                      | coordinates, the time zone of the clock time | `MappedLocalTime`: one, two or no moments (below) |
| chrono `DateTime<Tz>`           | `BadiDateTime`                      | coordinates               | the same moment; its Badí' date is the one in progress there |
| `BadiDateTime`                  | chrono `DateTime<Tz>`               | nothing                   | the same moment, on its clock; any other clock with `with_timezone` |
| `BadiDateTime`                  | `NaiveBadiDate`, `NaiveBadiDateTime`| nothing                   | drops the place |

### A clock time on a Badí' date, at a place

A Badí' date covers the evening of one Gregorian day, after sunset, and the
next Gregorian day until sunset. A clock time *t* on that date is:

- on the first evening, if *t* is at or after that evening's sunset;
- on the next day, if *t* is before that day's sunset.

Usually exactly one applies, and noon is always on the next day. Near sunset
it can be two moments (while sunsets get later each day) or none (while they
get earlier). Real cases in Littleton (39.613319 N, 105.016647 W,
`America/Denver`), with sunsets as the crate computes them (USNO, rounded to
the minute, agrees[^usno-api]):

| Badí' date      | Begins (sunset)          | Ends (sunset)            | *t*   | Moments |
|-----------------|--------------------------|--------------------------|-------|---------|
| 1 Jamál 183     | Mon 27 Apr 2026 19:50:12 | Tue 28 Apr 2026 19:51:12 | 19:00 | one: Tuesday (Monday 19:00 is still 19 Jalál) |
| 1 Jamál 183     | (same)                   | (same)                   | 19:51 | two: Monday and Tuesday |
| 1 Mashíyyat 183 | Sat 26 Sep 2026 18:50:20 | Sun 27 Sep 2026 18:48:42 | 18:50 | none: Saturday is still 19 ‘Izzat, Sunday is already 2 Mashíyyat |

Daylight-saving changes can also skip or repeat *t* on the civil clock. The
result is chrono's `MappedLocalTime`, as from chrono's
`NaiveDateTime::and_local_timezone`:[^chrono]

| Variant                       | Meaning                       |
|-------------------------------|-------------------------------|
| `Single(moment)`              | one moment, the usual case    |
| `Ambiguous(earliest, latest)` | *t* happens twice             |
| `None`                        | *t* never happens             |

Its helpers each return an `Option`: `.single()` only when there is one
moment; `.earliest()` and `.latest()` pick one of two, and are `None` only
when *t* never happens. The crate never picks for the caller.

## Equality and order

- `NaiveBadiDate`: equal when it is the same date. Ordered by year, then month
  (Ayyám-i-Há between Mulk and ‘Alá’), then day.
- `NaiveBadiDateTime`: equal when date and clock time match. Not ordered:
  whether 7 pm comes before or after noon on the same date depends on where
  the sun sets.
- `BadiDateTime`: equal and ordered by the moment, like chrono's `DateTime`.
  The same moment at two places is equal.

## Arithmetic

- `NaiveBadiDate`: add or subtract days; add or subtract months, with a
  `DayChangeAction` and an option to skip Ayyám-i-Há.
- `NaiveBadiDateTime`: add or subtract whole days, keeping the clock time.
  Hours and minutes need coordinates and a time zone.
- `BadiDateTime`: add or subtract a `TimeDelta`. This is exact elapsed time
  with one answer; the Badí' date is worked out again at its coordinates.
- The same clock time some days later ("7 pm in three days") is a clock time
  on a date, so it goes through `NaiveBadiDateTime`: add the days, then add
  coordinates and a time zone, which returns `MappedLocalTime`.

## Sweep tests

At several places and seasons, every minute across sunset:

1. Moment to date: the Badí' date never goes backward, and changes exactly
   once, at sunset.
2. Round trip: moment → `NaiveBadiDateTime` → back with the same coordinates
   and time zone gives
   `Single(the same moment)`, or `Ambiguous` with the original as one of its
   two moments.
3. Through one Badí' day in Badí' order (evening, midnight, day): every moment
   returned lies inside that day, and the moments only move forward.

## Supported range

- Before 172 BE: the new rules began when year 171 ended, at sunset on
  20 March 2015,[^uhj] so the formulas are not used. These years keep the
  dates celebrated in the West before then: Naw-Rúz on 21 March, the Birth of
  the Báb on 20 October and the Birth of Bahá'u'lláh on 12 November, their
  anniversaries in the Gregorian calendar.[^muhj-glossary][^muhj-147]
  Ayyám-i-Há has 5 days when that February has 29 days, otherwise 4; no
  primary source for this has been found yet. Quotes:
  [`docs/README.md`](README.md).
- 172–221 BE: the World Centre table is the authority for Naw-Rúz, the Twin
  Holy Birthdays and Ayyám-i-Há ([`docs/README.md`](README.md)). The formulas
  agree with it in every year.
- 222–1155 BE: calculated by the formulas, and unconfirmed. The World Centre
  has published no dates for these years, and the forecast of the Earth's
  slowing grows less certain the further ahead it goes.
- The last supported year is 1155 BE, which ends at Naw-Rúz 1156 (March 2999).
  The astronomy stops at the start of the year 3000: `solar-positioning`'s ΔT
  estimate ends there,[^delta-t] and so does ELP/MPP02 in
  `celestial-ephemeris`. Ayyám-i-Há needs the next Naw-Rúz, so 1156 BE, which
  ends in March 3000, cannot be completed. A test checks this edge: Naw-Rúz 1156
  computes, Naw-Rúz 1157 does not.
- Outside 1–1155 BE every operation returns `DateNotSupported`, as chrono
  returns `None` outside its range. It is never a partial answer.
- `is_confirmed()` checks the year: `true` up to 221 BE, `false` after.

## Errors

Nothing panics. Every operation that can fail returns a `Result`.
Deserializing checks a value the same way as creating it.

| Error                  | When |
|------------------------|------|
| `DateNotSupported`     | before 1 BE or after 1155 BE, in either calendar |
| `DayInvalid`           | the day is not in the month |
| `MonthInvalid`         | the month is not 1–19 or Ayyám-i-Há |
| `DayOfYearInvalid`     | the day of the year is 0 or past the end of the year |
| `LatitudeInvalid`, `LongitudeInvalid` | coordinates out of range |
| `TimeZoneHasNoLocation`| `Coordinates::approximate_from_time_zone` with a zone that has no place |
| `CalculationFailed`    | an astronomical calculation fails inside the supported range (not expected; never replaced by a guess) |

## Open questions

- Which types have `is_approximate()`: `Coordinates` only, or also the
  results made from them.

## Notes

[^uhj]: The Universal House of Justice, letter to the Bahá'ís of the World,
    10 July 2014,
    <https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1>.

[^muhj-glossary]: *Messages from the Universal House of Justice 1963–1986*,
    Glossary (by the volume's editors), entries "Holy Day" and "Naw-Rúz",
    <https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/muhj-1963-1986/muhj-1963-1986.pdf>.

[^muhj-147]: The Universal House of Justice, "Laws of the Kitáb-i-Aqdas Not
    Binding in the West", *Messages from the Universal House of Justice
    1963–1986*, ¶147.16, item IV.D.(1)(f); same file as above.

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

[^delta-t]: `solar-positioning`, module `delta_t`: Espenak and Meeus, with
    Espenak's 2014 update; from 2015, a fit to IERS observations through
    mid-2026, then to the median of Agnew's (2026) simulations,
    <https://docs.rs/solar-positioning/0.8.0/solar_positioning/delta_t/>.

[^solar-positioning]: `solar-positioning`,
    <https://github.com/klausbrunner/solarpositioning-rs>.

[^de440]: NASA Jet Propulsion Laboratory, planetary and lunar ephemerides,
    <https://ssd.jpl.nasa.gov/planets/eph_export.html>.

[^usno]: US Naval Observatory, "Rise, Set, and Twilight Definitions",
    <https://aa.usno.navy.mil/faq/RST_defs>.

[^usno-api]: US Naval Observatory, "Sun and Moon Data for One Day", API,
    <https://aa.usno.navy.mil/api/rstt/oneday?date=2026-04-27&coords=39.613319,-105.016647&tz=-7&dst=true>
    (change `date` for the other days).

[^aqdas-10]: Bahá'u'lláh, *The Kitáb-i-Aqdas*, ¶10,
    <https://www.bahai.org/r/474608985>.

[^aqdas-note-17]: *The Kitáb-i-Aqdas*, Notes, note 17,
    <https://www.bahai.org/r/896863119>.

[^synopsis]: *The Kitáb-i-Aqdas*, Synopsis and Codification,
    <https://www.bahai.org/r/195359824>.

[^iana]: IANA, Time Zone Database, <https://www.iana.org/time-zones>.

[^chrono]: chrono documentation, <https://docs.rs/chrono>.
