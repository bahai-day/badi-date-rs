# Dates, times and locations

How badi-date represents Badí' dates and times, and how it handles every case.
Status: agreed design for 0.3.0, not yet implemented.

## What the calendar fixes

- A Badí' day begins at sunset and ends at the next sunset ([UHJ letter of
  10 July 2014][uhj]).
- Naw-Rúz and the Twin Holy Birthdays are set for the whole world, with Ṭihrán
  as the point of reference ([UHJ letter][uhj]). So a Badí' **date** is the
  same everywhere. Only the clock times at which it begins and ends depend on
  the place.
- Each Badí' date ends on one Gregorian day, the same everywhere, and began at
  sunset the evening before. bahai.org lists dates this way
  ([`docs/README.md`](README.md)).

## Types

The types mirror chrono's, so anyone who knows chrono knows what each holds.
"Naive" means no location is attached. No type holds an optional location.

| badi-date           | Holds                                     | Like chrono's   |
|---------------------|-------------------------------------------|-----------------|
| `NaiveBadiDate`     | a Badí' date                              | `NaiveDate`     |
| `NaiveBadiDateTime` | a Badí' date and a clock time             | `NaiveDateTime` |
| `BadiDateTime`      | one moment, at a `Location`               | `DateTime<Tz>`  |
| `Location`          | coordinates and a civil time zone         |                 |

- Clock times are chrono's `NaiveTime`. Noon is noon in both calendars.
- There is no "date with a location" type. A date needs no location, and a
  moment needs a time. chrono deprecated its `Date<Tz>` for the same reason.
- Holy Days, Feasts, the Fast and Ayyám-i-Há are methods on `NaiveBadiDate`.
  They need no location.

Which to use:

- A real moment (now, a time from a database): `BadiDateTime`. It never loses
  anything, and its arithmetic is exact.
- A date (a calendar, a Holy Day): `NaiveBadiDate`.
- A clock time announced on a date ("noon on 17 Raḥmat"): `NaiveBadiDateTime`.

## Location

A `Location` always has both **coordinates** (WGS-84), for where the sun sets,
and a **time zone** (`chrono_tz::Tz`), for which civil clock shows the times.

| Constructor                      | Coordinates                                  | Errors |
|----------------------------------|----------------------------------------------|--------|
| `Location::new(coordinates, tz)` | as given                                     | `LatitudeInvalid` outside −90…90, `LongitudeInvalid` outside −180…180 (NaN and infinity included) |
| `Location::from_time_zone(tz)`   | the zone's main city, from IANA's `zone1970.tab` ([IANA tz database][iana]); an estimate | `TimeZoneHasNoLocation` for zones with no place |

- `Location::new` accepts every time zone, including the fixed-offset zones
  used at sea. A ship knows its position.
- Coordinates and time zone need not match. Littleton's coordinates with
  Tokyo's time zone give Littleton's sunset, shown on Tokyo's clock.
- `Location::TEHRAN` is 35.6892 N, 51.3890 E, `Asia/Tehran`. Ṭihrán decides
  on which day Naw-Rúz and the Twin Holy Birthdays fall, for the whole world
  ([UHJ letter][uhj]). It is not a world clock: each day still begins at
  local sunset.

Time zones with no place (tz 2025b, in chrono-tz 0.10.4): `Etc/UTC`,
`Etc/GMT` and their other names (`UTC`, `UCT`, `Universal`, `Zulu`, `GMT`,
`GMT0`, `GMT+0`, `GMT-0`, `Greenwich`, and `Etc/` forms), and the 26 fixed
offsets `Etc/GMT-14` to `Etc/GMT+12`. `Greenwich` is UTC, not London. A UTC
time zone with no coordinates is most often server time passed by mistake.
Old short names such as `EST` and `MST7MDT` name city zones, so they work.

## When a day begins

At a location, a Badí' day begins at sunset at its coordinates (from the
`sunrise` crate), shown on its clock. It begins at 18:00 on that clock instead
above 66° north or south (crate rule; no official source), and on days when
the sun does not set or does not rise.

## Conversions

| From                            | To                                  | Needs      | Result |
|---------------------------------|-------------------------------------|------------|--------|
| `NaiveBadiDate`                 | Gregorian `NaiveDate`               | nothing    | the Gregorian day the Badí' date ends on |
| Gregorian `NaiveDate`           | `NaiveBadiDate`                     | nothing    | the Badí' date that ends on that day |
| `NaiveBadiDate` + `NaiveTime`   | `NaiveBadiDateTime`                 | nothing    | always |
| `NaiveBadiDate`                 | start, end                          | `Location` | the `BadiDateTime` of the sunset that begins or ends it |
| `NaiveBadiDateTime`             | `BadiDateTime`                      | `Location` | `MappedLocalTime`: one, two or no moments (below) |
| chrono `DateTime<Tz>`           | `BadiDateTime`                      | `Location` | the same moment; its Badí' date is the one in progress there |
| `BadiDateTime`                  | chrono `DateTime<Tz>`               | nothing    | the same moment, on the location's clock |
| `BadiDateTime`                  | `NaiveBadiDate`, `NaiveBadiDateTime`| nothing    | drops the location |

### A clock time on a Badí' date, at a location

A Badí' date covers the evening of one Gregorian day, after sunset, and the
next Gregorian day until sunset. A clock time *t* on that date is:

- on the first evening, if *t* is at or after that evening's sunset;
- on the next day, if *t* is before that day's sunset.

Usually exactly one applies, and noon is always on the next day. Near sunset
it can be two moments (while sunsets get later each day) or none (while they
get earlier). Real cases in Littleton (39.613319 N, 105.016647 W,
`America/Denver`), with sunsets from the `sunrise` crate:

| Badí' date      | Begins (sunset)          | Ends (sunset)            | *t*   | Moments |
|-----------------|--------------------------|--------------------------|-------|---------|
| 1 Jamál 183     | Mon 27 Apr 2026 19:49:24 | Tue 28 Apr 2026 19:50:25 | 19:00 | one: Tuesday (Monday 19:00 is still 19 Jalál) |
| 1 Jamál 183     | (same)                   | (same)                   | 19:50 | two: Monday and Tuesday |
| 1 Mashíyyat 183 | Sat 26 Sep 2026 18:51:18 | Sun 27 Sep 2026 18:49:39 | 18:50 | none: Saturday is still 19 ‘Izzat, Sunday is already 2 Mashíyyat |

Daylight-saving changes can also skip or repeat *t* on the civil clock. The
result is chrono's `MappedLocalTime`, as from chrono's
`NaiveDateTime::and_local_timezone` ([chrono][chrono]):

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
  The same moment at two locations is equal.

## Arithmetic

- `NaiveBadiDate`: add or subtract days; add or subtract months, with a
  `DayChangeAction` and an option to skip Ayyám-i-Há.
- `NaiveBadiDateTime`: add or subtract whole days, keeping the clock time.
  Hours and minutes need a location.
- `BadiDateTime`: add or subtract a `TimeDelta`. This is exact elapsed time
  with one answer; the Badí' date is worked out again at the location.
- The same clock time some days later ("7 pm in three days") is a clock time
  on a date, so it goes through `NaiveBadiDateTime`: add the days, then add
  the location, which returns `MappedLocalTime`.

## Sweep tests

At several locations and seasons, every minute across sunset:

1. Moment to date: the Badí' date never goes backward, and changes exactly
   once, at sunset.
2. Round trip: moment → `NaiveBadiDateTime` → back with the location gives
   `Single(the same moment)`, or `Ambiguous` with the original as one of its
   two moments.
3. Through one Badí' day in Badí' order (evening, midnight, day): every moment
   returned lies inside that day, and the moments only move forward.

## Supported range

- Years 1–221 BE; anything outside returns `DateNotSupported`.
- 172–221 BE: the World Centre table is the authority for Naw-Rúz, the Twin
  Holy Birthdays and Ayyám-i-Há ([`docs/README.md`](README.md)).
- Before 172 BE: Naw-Rúz 21 March, Twin Holy Birthdays 20 October and
  12 November, 5 days of Ayyám-i-Há when that February has 29 days.

## Errors

Nothing panics. Every operation that can fail returns a `Result`.
Deserializing checks a value the same way as creating it.

| Error                  | When |
|------------------------|------|
| `DateNotSupported`     | the result is outside 1–221 BE |
| `DayInvalid`           | the day is not in the month |
| `MonthInvalid`         | the month is not 1–19 or Ayyám-i-Há |
| `DayOfYearInvalid`     | the day of the year is 0 or past the end of the year |
| `LatitudeInvalid`, `LongitudeInvalid` | coordinates out of range |
| `TimeZoneHasNoLocation`| `Location::from_time_zone` with a zone that has no place |

## Open questions

- Round sunset to the minute? Littleton and Denver begin a day seconds apart.
- Keep the fixed 18:00 above 66°, or use it only when the sun does not set?
- Should a `from_time_zone` location say its coordinates are an estimate?
- Times relative to sunset, such as a commemoration two hours after sunset.
- The name `Location`.

## Steps

1. Fetch `zone1970.tab` from IANA, check it against real places, embed it, and
   map other names (such as `US/Mountain`) to their zones.
2. Write failing tests for each rule above, then add the types and remove
   `LocalBadiDate` and `LocalBadiDateLike`.
3. Carry over the panic-free work: sunset math, `Result` everywhere, checked
   deserializing.
4. Update README, example and CHANGELOG, with notes for apps moving from
   `LocalBadiDate`; include this file in the crate documentation.

[uhj]: https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1
[iana]: https://www.iana.org/time-zones
[chrono]: https://docs.rs/chrono
