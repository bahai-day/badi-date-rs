# Clock regions

In some places the Badí‘ day begins and ends at a clock time instead of
sunset. [`ClockRegion`](crate::ClockRegion) lists every region, its times,
and the sources for its rule and boundary.

## Clock times in the far north and south

The Kitáb-i-Aqdas says that in regions where days and nights grow long, times
are "gauged by clocks", and that this applies to fasting.[^aqdas-10][^aqdas-note-17][^synopsis]
The Universal House of Justice leaves the line and clock times to each
National Spiritual Assembly.[^uhj-1976-1978]

| Where | Day begins (evening) | Sunrise (morning) | Noon |
|---|---|---|---|
| Outside every region, within 60° north or south | Real sunset | Real sunrise | Solar noon |
| Inside a clock region | Region's rule | Region's rule | Goes with sunrise |
| Outside every region, beyond 60° north or south (the fallback) | 18:00 on the clock | 06:00 on the clock | 12:00 standard time |

- **Region times vary.** A region's clock time can be on the clock or in
  standard time (18:00 standard time is 19:00 on the clock during one hour of
  daylight saving). Some regions also use the real Sun during the Fast.
  Each [`ClockRegion`](crate::ClockRegion) variant's docs give its exact times.
- **Noon goes with sunrise.** Where sunrise is by the Sun, noon is solar noon;
  where sunrise is by the clock, noon is 12:00 standard time (13:00 on the
  clock during one hour of daylight saving). This is [`Location::noon`](crate::Location::noon).
- **Not set by regions.** [`Location::solar_noon`](crate::Location::solar_noon) and
  [`Location::solar_midnight`](crate::Location::solar_midnight) follow the Sun everywhere (also on `BadiDate` and
  `BadiMoment`). On `BadiDate` and `BadiMoment`, `standard_noon` and
  `standard_midnight` use 12:00 and 00:00 standard time (13:00 and 01:00 on the
  clock during one hour of daylight saving).
- **Real Sun times are always available.** [`Location::real_sunrise`](crate::Location::real_sunrise) and
  [`Location::real_sunset`](crate::Location::real_sunset) ignore clock regions and the fallback and return
  `Ok(None)` when the Sun does not rise or set. On a `BadiMoment`, `real_sunrise`
  and `real_sunset` return `Option<ZonedDateTime>` and panic on calculation
  failure.

Clock times cannot be turned off, and users cannot set their own latitude line
or clock times. Like time zone rules, they are fixed in the crate; use the
`real_*` methods above for astronomical times.

## The 60° fallback

Beyond 60° north or south and outside every clock region, the fallback sets
18:00 and 06:00 on the clock. No Bahá’í body set a general latitude for places
without a national rule: the Universal House of Justice leaves that to each
National Spiritual Assembly. So 60° is the crate's own provisional fallback —
it applies only outside regions and never overrides one. Three reasons led to
the choice of 60°:

1. **A National Spiritual Assembly already chose it.** Canada's National
   Spiritual Assembly set 06:30 and 18:00 year-round at and north of 60° for
   Canada, citing "great inequalities in the hours of daylight and darkness"
   (sources on [`ClockRegion::Canada`](crate::ClockRegion::Canada)). The
   fallback uses 18:00; its 06:00 sunrise comes from badiDate, cited with 18:00
   in `[fallback]` in `docs/clock-regions.toml`.

2. **A large swing between summer and winter daylight.** These figures are
   lengths of time, not clock times. At 60° north, daylight lasts **18 h 52 min**
   at the summer solstice (with **5 h 08 min** of night) and **5 h 52 min** at
   the winter solstice (with **18 h 08 min** of night): a **13-hour** swing in
   day length, and the same 13-hour swing in reverse in night length:

   | Latitude | Summer day length | Summer night length | Winter day length | Winter night length | Day-length swing |
   |---|---|---|---|---|---|
   | 30° N | 14 h 05 min | 9 h 55 min | 10 h 13 min | 13 h 47 min | 3 h 52 min |
   | 60° N | 18 h 52 min | 5 h 08 min | 5 h 52 min | 18 h 08 min | 13 h 00 min |
   | 66° N | 24 h 00 min | 0 h 00 min | 2 h 47 min | 21 h 13 min | 21 h 13 min |

   Solstices of 2027, the example's default year; night length is 24 hours
   minus day length. Day length is the span from sunrise to sunset, so time-zone
   offsets and daylight saving do not change it. Further north, 66° reaches
   24-hour days (midnight sun, about 19 continuous days without a sunset) and
   days under 3 hours long.

   The [`latitude_day_lengths`](https://docs.rs/crate/badi-date/latest/source/examples/latitude_day_lengths.rs)
   example shows how to compute sunrise, sunset, and day length with
   `Location::real_sunrise` and `Location::real_sunset`. Run
   `cargo run --example latitude_day_lengths` for these latitudes with
   sunrise–sunset times, or pass latitudes, a range, a year, or negative
   latitudes for the southern hemisphere (see `--help`).

3. **Easy to remember.** 60° is a round number people can remember without a
   table; a cutoff such as 59° or 61° would leave people unsure whether clock
   times or the Sun apply.

## Which date a time method uses

| Method | Date used | Returns |
|---|---|---|
| [`Location::sunset`](crate::Location::sunset) | Gregorian `day`: sunset on its evening, ending the Badí‘ date that ends on `day` | `Result<ZonedDateTime, Error>` |
| [`Location::sunrise`](crate::Location::sunrise) | Gregorian `day`: sunrise on its morning | `Result<ZonedDateTime, Error>` |
| [`Location::noon`](crate::Location::noon) | Gregorian `day`: noon on that day | `Result<ZonedDateTime, Error>` |
| [`BadiDate::start`](crate::BadiDate::start) | This Badí‘ date: the sunset that begins it | `BadiMoment` |
| [`BadiDate::end`](crate::BadiDate::end) | This Badí‘ date: the sunset that ends it | `Result<BadiMoment, Error>` |
| `BadiDate` [`sunrise`](crate::BadiDate::sunrise) / [`noon`](crate::BadiDate::noon) | Sunrise / noon during this Badí‘ date, on the morning it ends | `BadiMoment` |
| `BadiMoment` [`sunrise`](crate::BadiMoment::sunrise) / [`noon`](crate::BadiMoment::noon) | Sunrise / noon for the `BadiMoment`'s Badí‘ date | `BadiMoment` |

- **Skipped civil dates** (Samoa on 30 December 2011): `Location::sunset` returns
  the previous evening's sunset; `Location::sunrise` and `Location::noon` return
  the next non-skipped day's time. On a `BadiDate` that never happens there,
  `start`, `sunrise`, and `noon` give the start, sunrise, and noon of the next
  date that does happen there.
- **Errors and panics.** `Location` methods and `BadiDate::end` return `Result`
  (`BadiDate::end` fails with [`Error::DateNotSupported`](crate::Error::DateNotSupported)
  on 19 ‘Alá’ 1155 BE). `BadiDate::start`, `BadiDate::sunrise`, `BadiDate::noon`,
  `BadiMoment::sunrise`, and `BadiMoment::noon` panic if the calculation fails.

## Boundaries and data

- **Civil territory.** A region's outline is the territory its civil government
  defines by law (a country, or a state or province such as Alaska), from that
  government's official data — not a Bahá’í community's own area. Disputed
  territory is not handled. Boundary and data sources, with retrieval dates, are
  on each `ClockRegion` variant and in `[[rulings]]` in `docs/clock-regions.toml`.
- **Kept only where different.** A region's shape is kept only where its times
  differ from the fallback, so [`Location::clock_region`](crate::Location::clock_region) can return `None` in
  part of a country even where a national rule exists.
- **Simplified and compiled in.** Shapes are simplified to keep the crate small
  (within 20 m of official land borders; other tolerances are in
  `docs/clock-regions.toml`). They are compiled into Rust source; nothing is
  read or can fail at run time in `Location::clock_region`,
  [`ClockRegion::polygons`](crate::ClockRegion::polygons), or [`ClockRegion::bounds`](crate::ClockRegion::bounds).

## Other Badí‘ libraries

High-latitude clock rules in other Badí‘ calendar libraries:

| Library | Latitude or region rule | Source |
|---|---|---|
| `badi-date` (this crate) | Region shapes; 60° N/S fallback outside them | This page |
| badiDate (JavaScript/TypeScript) | Drawn polygons: Canada above 60° N, Finland, Iceland, Norway, Sweden (Norrland), Alaska; no single latitude line | [^badidate] |
| BadiDateSwift (Swift) | Drawn polygons for the same six regions as badiDate; no latitude cutoff | [^swift] |
| `badi_date` (Dart, Soroosh) | 66° N and 66° S: beyond them, or without coordinates, day start is 18:00 | [^soroosh] |
| badidatetime (Python) | No latitude cutoff or fixed-time rule found; sunset is computed at the given coordinates (defaults to Ṭihrán) | [^py] |

## Rebuilding and checking

The regions are built only by `tools/clock-regions` from `docs/clock-regions.toml`.
To reproduce them, run `cargo run` in `tools/clock-regions`. The boundary rules,
method, sources, and checks are in the
[tool README](https://github.com/bahai-day/badi-date-rs/blob/main/tools/clock-regions/README.md).

[^aqdas-10]: Bahá’u’lláh, *The Kitáb-i-Aqdas*, ¶10,
    <https://www.bahai.org/r/474608985>, retrieved 31 December 2026.

[^aqdas-note-17]: *The Kitáb-i-Aqdas*, Notes, note 17,
    <https://www.bahai.org/r/896863119>, retrieved 31 December 2026.

[^synopsis]: *The Kitáb-i-Aqdas*, Synopsis and Codification,
    <https://www.bahai.org/r/195359824>, retrieved 31 December 2026.

[^uhj-1976-1978]: Letters written on behalf of the Universal House of
    Justice, 27 July 1976 and 13 June 1978, in *Notes on Obligatory Prayers
    and Ablutions*, quoted in *Lights of Guidance*, "In High Latitudes the
    National Spiritual Assembly May Fix Hours of Prayer and Fasting by the
    Clock", <https://oceanoflights.org/lights-of-guidance-039-en/>,
    retrieved 31 December 2026.

[^badidate]: Jan Greis, badiDate, `DOCUMENTATION.md` ("Locations for Which Fixed
    Times are Used") and `src/clockLocations.ts`, commit 89baa492,
    <https://github.com/janrg/badiDate/blob/89baa492/DOCUMENTATION.md>,
    retrieved 1 January 2027.

[^swift]: Armin Haghi, BadiDateSwift, `Sources/BadiDateSwift/ClockLocation.swift`
    and `Generated/ClockLocationPolygons.swift`, commit 65cc3068,
    <https://github.com/arminhaghi/BadiDateSwift/blob/65cc3068/Sources/BadiDateSwift/ClockLocation.swift>,
    retrieved 1 January 2027.

[^soroosh]: Soroosh, `badi_date` (Dart), `lib/badi_date.dart`, lines 123–137,
    commit 90c40b8, <https://github.com/Soroosh/badi_date/blob/90c40b8/lib/badi_date.dart>,
    retrieved 1 January 2027.

[^py]: Carl J. Nobile, badidatetime (Python), `badidatetime/badi_calendar.py`,
    lines 28 and 96–110, commit aaaaa2f,
    <https://github.com/cnobile2012/bahai-calendar/blob/aaaaa2f/badidatetime/badi_calendar.py>,
    retrieved 1 January 2027.
