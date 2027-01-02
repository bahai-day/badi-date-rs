//! Rust implementation of the Badí‘ (Bahá’í) calendar.
//!
//! The [Badí‘ calendar](guide::calendar) is a solar calendar introduced by
//! [the Báb](https://www.bahai.org/the-bab) and confirmed by
//! [Bahá’u’lláh](https://www.bahai.org/bahaullah), the twin Founders of the
//! [Bahá’í Faith](https://www.bahai.org). It has 19 months of 19 days each, named after attributes of God,
//! plus four or five intercalary days of
//! [Ayyám-i-Há](guide::calendar#ayyám-i-há). [Naw-Rúz](guide::calendar#naw-rúz),
//! the New Year, falls at the March equinox (the spring or vernal equinox in
//! the Northern Hemisphere), and each day runs from sunset to
//! sunset.
//!
//! `badi-date` converts between Badí‘ and Gregorian dates, performs
//! arithmetic in either calendar, finds local sunset, sunrise, and solar noon (see [Clock regions](guide::clock_regions)) for
//! prayers and fasting, and provides the Bahá’í [Holy Days](guide::calendar#the-holy-days),
//! [Nineteen Day Feasts](guide::calendar#the-nineteen-day-feast),
//! [Ayyám-i-Há](guide::calendar#ayyám-i-há), and [the Fast](guide::calendar#the-fast) for years 1 to 1155 of
//! the [Bahá’í Era](guide::calendar#the-year) (BE, March 1844 to March 2999).
//!
//! Dates, times, and time zones are computed with [Jiff](https://docs.rs/jiff).
//! Chrono and Chrono-Tz are [deprecated and no longer
//! maintained](https://rustsec.org/advisories/RUSTSEC-2026-0543.html), and their
//! maintainers [recommend moving to Jiff](guide::migration_0_3#why-jiff), which
//! handles Internet Assigned Numbers Authority (IANA) time zones. The optional
//! [`chrono-compat`](#cargo-features)
//! feature converts between Chrono and this crate; updating from 0.2 is
//! covered in [Migrating to 0.3](guide::migration_0_3).
//!
//! # Quick start
//!
//! Add `badi-date` and [Jiff](https://docs.rs/jiff) to your project. Jiff supplies
//! the Gregorian dates, time zones, and time spans the crate works with:
//!
//! ```sh
//! cargo add badi-date@0.3 jiff@1
//! ```
//!
//! A [Badí‘ day](guide::calendar#the-day) runs from **sunset to sunset**, and its Gregorian date
//! is the day on which it **ends**. [Naw-Rúz](guide::calendar#naw-rúz) 184 BE (the Bahá’í New
//! Year) is 21 March 2027, so it begins at local sunset on 20 March.
//! This program finds Naw-Rúz from its Badí‘ year, converts it to its
//! Gregorian date, checks its [Holy Day](guide::calendar#the-holy-days),
//! and finds when it begins in Nairobi:
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::{civil::Date, tz};
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let naw_ruz = BadiDate::naw_ruz(184)?;
//!     let gregorian = Date::from(naw_ruz);
//!     assert_eq!(gregorian, Date::new(2027, 3, 21)?);
//!     assert_eq!(BadiDate::try_from(gregorian)?, naw_ruz);
//!     assert_eq!(naw_ruz.holy_day().map(|c| c.holy_day()), Some(BahaiHolyDay::NawRuz));
//!     assert_eq!(naw_ruz.to_string(), "184-01-01");
//!
//!     let nairobi = Location::new(
//!         Coordinates::new(-1.2921, 36.8219)?,
//!         tz::get!("Africa/Nairobi"),
//!     );
//!     let start = naw_ruz.start(&nairobi);
//!     assert_eq!(start.zoned_date_time().date(), Date::new(2027, 3, 20)?);
//!     println!("Naw-Rúz begins at {}", start.zoned_date_time());
//!     println!("The Badí‘ date and time right now in Nairobi: {}", nairobi.now().local());
//!     Ok(())
//! }
//! ```
//!
//! # Common tasks
//!
//! Start with the task you need. Each link goes to a complete example.
//!
//! - **Convert between Badí‘ and Gregorian dates:** `BadiDate::try_from(date)`
//!   and `Date::from(badi_date)` — [Constructing and converting dates](#constructing-and-converting-dates).
//! - **Get the current Badí‘ date and time at a location:** `location.now()` —
//!   [Today, locations, and time zones](#today-locations-and-time-zones).
//! - **Find the next Feast or Holy Day:** `next_feast` and `next_holy_day` —
//!   [Finding Holy Days, Feasts, and events](#finding-holy-days-feasts-and-events).
//! - **Build a calendar or list events:** `BahaiEvent::in_month` and
//!   `BahaiEvent::in_gregorian_month` — [Finding Holy Days, Feasts, and events](#finding-holy-days-feasts-and-events).
//! - **Schedule a local reminder:** `Location::at`, then `LocalMoments::one`,
//!   `earliest`, or `latest` — [Scheduling a local time](#scheduling-a-local-time).
//! - **Find sunrise, noon, or sunset for prayer and fasting:** `Location::sunrise`,
//!   `noon`, and `sunset` — [Today, locations, and time zones](#today-locations-and-time-zones).
//! - **Format or parse a date with a custom format:** `format`, `format_localized`,
//!   and `strptime` (requires `unstable-format`) —
//!   [Formatting and parsing](#formatting-and-parsing).
//! - **Add or subtract time, including across sunset:** `+`, `-`, and `checked_add` —
//!   [Arithmetic and iteration](#arithmetic-and-iteration).
//!
//! # Guides
//!
//! - [Understanding the Badí‘ calendar](guide::calendar): where it comes from,
//!   its months and Holy Days, and how the dates are set
//! - [How the dates are computed and checked](guide::dates): the astronomy
//!   behind them
//! - [Clock regions](guide::clock_regions): where the day begins at a clock time
//!   instead of sunset, and why
//! - [Works Cited](guide::sources): the Bahá’í texts, with links to the originals
//! - [Migrating to 0.3](guide::migration_0_3): updating code from 0.2 or Chrono
//!
//! # Using the library
//!
//! ## Choosing a type
//!
//! | Type | Use it for | Jiff counterpart |
//! |---|---|---|
//! | [`BadiDate`] | A Badí‘ date without a time or place, such as 1 Bahá 184 | [`jiff::civil::Date`] |
//! | [`BadiDateTime`] | A Badí‘ date and a wall-clock time with no place, such as 5 Qawl 183 at 13:06 | [`jiff::civil::DateTime`] |
//! | [`BadiMoment`] | An exact instant at a [`Location`] (coordinates and a time zone), such as sunset in Vancouver | [`jiff::ZonedDateTime`] |
//!
//! [`use badi_date::prelude::*;`](prelude) imports the main types and
//! [`BadiDateLike`], the trait with methods shared by all three: components,
//! observances (`holy_day`, `events`), and [arithmetic](#arithmetic-and-iteration)
//! (`checked_add`, `series`). A [`Location`] pairs [`Coordinates`] (latitude and
//! longitude, for the Sun) with an IANA
//! time zone (for the local clock); create
//! one with [`Location::new`] and pass it to methods such as [`BadiDate::start`].
//!
//! ## Constructing and converting dates
//!
//! Build dates from Badí‘ components, from [Naw-Rúz](guide::calendar#naw-rúz) of a year, or from
//! [Ayyám-i-Há](guide::calendar#ayyám-i-há); convert to and from Gregorian dates; and read
//! components through [`BadiDateLike`]:
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::civil::Date;
//!
//! let day_one = BadiDate::ayyamiha(183, 1)?;
//! assert_eq!(day_one.month(), BadiMonth::AyyamIHa);
//! assert_eq!(day_one.day(), 1);
//! assert_eq!(day_one.to_string(), "183-00-01");
//!
//! let naw_ruz = BadiDate::naw_ruz(183)?;
//! assert_eq!(naw_ruz, BadiDate::new(183, BadiMonth::Baha, 1)?);
//! assert_eq!(naw_ruz.day_of_year(), 1);
//!
//! let second_day = BadiDate::from_day_of_year(183, 2)?;
//! assert_eq!(second_day, BadiDate::new(183, BadiMonth::Baha, 2)?);
//!
//! let gregorian = Date::new(2026, 3, 21)?;
//! assert_eq!(BadiDate::try_from(gregorian)?, naw_ruz);
//! assert_eq!(Date::from(naw_ruz), gregorian);
//! # Ok::<(), badi_date::Error>(())
//! ```
//!
//! With a timestamp instead of a Gregorian date, use [`BadiMoment::at`] to find
//! the Badí‘ day in progress at a [`Location`]. The [`Named`] trait gives month, weekday, and
//! year names and meanings, and [`BadiDateLike`] gives a date's place in the
//! [cycles of years](guide::calendar#cycles-of-years):
//!
//! ```rust
//! use badi_date::langid;
//! use badi_date::prelude::*;
//!
//! let date = BadiDate::new(184, BadiMonth::Qawl, 5)?;
//! assert_eq!(date.month().transliteration(), "Qawl");
//! assert_eq!(date.month().meaning(&langid!("en")), "Speech");
//! assert_eq!(date.vahid(), 10);
//! assert_eq!(date.year_in_vahid(), YearName::Ahad);
//! # Ok::<(), badi_date::Error>(())
//! ```
//!
//! ## Today, locations, and time zones
//!
//! `Date::from(badi_date)` gives the same Gregorian date everywhere (the day the
//! Badí‘ date ends), but **which Badí‘ day is in progress right now** depends
//! on local sunset. [`Location::now`] returns the [`BadiMoment`] for right now,
//! and [`BadiMoment::at`] does the same for any timestamp. If you know only the
//! time zone, [`Location::approximate_from_time_zone`] uses its main city and
//! marks it approximate. For rough coordinates from a device's privacy setting,
//! use [`Location::new_approximate`] or [`Location::approximate`]; read
//! [`Location::is_approximate`] (also on [`BadiMoment`]) to tell users their
//! location is approximate.
//!
//! - **Sunrise, noon, and sunset for observance:** [`Location::sunrise`],
//!   [`Location::noon`], and [`Location::sunset`] follow the Sun, except in a
//!   [clock region](guide::clock_regions) with fixed clock times or
//!   [beyond 60° north or south](guide::calendar#the-day), where 06:00, 12:00
//!   standard time, and 18:00 replace them. [`Location::clock_region`] returns
//!   the region at a location.
//! - **Astronomical sunrise and sunset:** [`Location::real_sunrise`] and
//!   [`Location::real_sunset`] ignore clock rules and return `Ok(None)` when the
//!   Sun does not rise or set. On a `BadiMoment`, they return
//!   `Option<ZonedDateTime>` and panic on calculation failure.
//!   [`BadiMoment::day_duration`] gives the length from the day's start to its end.
//! - **Noon and midnight:** `solar_noon` and `solar_midnight` follow the Sun
//!   (`Location::solar_noon(day)` or `moment.solar_noon()`). `standard_noon` and
//!   `standard_midnight` use 12:00 and 00:00 standard time (13:00 and 01:00 on
//!   the clock with one hour of daylight saving). Midnight comes before noon.
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::{civil::Date, tz};
//!
//! let vancouver = Location::new(
//!     Coordinates::new(49.2827, -123.1207)?,
//!     tz::get!("America/Vancouver"),
//! );
//!
//! let sunset = vancouver.sunset(Date::new(2026, 6, 21)?)?;
//! let sunrise = vancouver.sunrise(Date::new(2026, 6, 22)?)?;
//! assert_eq!(sunset.date(), Date::new(2026, 6, 21)?);
//! assert_eq!(sunrise.date(), Date::new(2026, 6, 22)?);
//!
//! let kathmandu = Location::approximate_from_time_zone(tz::get!("Asia/Kathmandu"))?;
//! assert!(kathmandu.is_approximate());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! A [`BadiMoment`] keeps the exact instant, so converting it back needs no
//! rounding. [`Location::now`] uses the same constructor with the current time.
//! Date-navigation methods such as [`BadiDateLike::next_naw_ruz`] also work on
//! the moment:
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::{Timestamp, tz};
//!
//! let nairobi = Location::approximate_from_time_zone(tz::get!("Africa/Nairobi"))?;
//! let timestamp: Timestamp = "2027-03-21T12:00:00Z".parse()?;
//! let moment = BadiMoment::at(timestamp, &nairobi)?;
//!
//! assert_eq!(moment.badi_date(), BadiDate::naw_ruz(184)?);
//! assert_eq!(moment.zoned_date_time().timestamp(), timestamp);
//! assert_eq!(Timestamp::from(moment.clone()), timestamp);
//! assert_eq!(moment.next_naw_ruz()?.badi_date(), BadiDate::naw_ruz(185)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Finding Holy Days, Feasts, and events
//!
//! The observances are the [Holy Days](guide::calendar#the-holy-days),
//! [Nineteen Day Feasts](guide::calendar#the-nineteen-day-feast),
//! [Ayyám-i-Há](guide::calendar#ayyám-i-há), and [the Fast](guide::calendar#the-fast).
//! [`BahaiEvent`] has variants `Feast`, `Fast`, `AyyamIHa`, and
//! `HolyDay(BahaiHolyDay)`. On a [`BadiDateLike`] value, `holy_day()` returns
//! `Option<`[`Commemoration`]`>`, `events()` a `BTreeSet<BahaiEvent>` (Naw-Rúz is
//! both a Feast and a Holy Day), and `is_feast()` and `is_work_suspended()` a `bool`.
//!
//! A [`Commemoration`] carries a [`BahaiHolyDay`] and its [`CommemorationRule`],
//! from the letters of the Universal House of Justice:
//! [`AllDay`](CommemorationRule::AllDay) (no set hour),
//! [`StandardTime`](CommemorationRule::StandardTime) (a set hour in standard
//! time), or [`AfterSunset`](CommemorationRule::AfterSunset) (after sunset).
//! [`Commemoration::moment`] is `None` on a `BadiDate` or `BadiDateTime`, and is
//! filled in for rules with a set time on a `BadiMoment` or via
//! [`Location::holy_day`].
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::{civil::Time, tz};
//!
//! // On a BadiDate, holy_day() gives the rule but no moment.
//! let ridvan_1 = BadiDate::new(183, BadiMonth::Jalal, 13)?;
//! let c = ridvan_1.holy_day().expect("First Day of Riḍván");
//! assert_eq!(c.holy_day(), BahaiHolyDay::Ridvan1st);
//! assert_eq!(*c.rule(), CommemorationRule::StandardTime(Time::constant(15, 0, 0, 0)));
//! assert!(c.moment().is_none());
//!
//! // With a location, the exact time is filled in.
//! let tokyo = Location::new(
//!     Coordinates::new(35.6762, 139.6503)?,
//!     tz::get!("Asia/Tokyo"),
//! );
//! let c = tokyo.holy_day(BahaiHolyDay::MartyrdomOfTheBab, 183)?;
//! let moment = c.moment().expect("StandardTime has a moment");
//! // Japan has no daylight saving time, so noon standard = 12:00 on the clock.
//! assert_eq!(moment.time().hour(), 12);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! `next_feast`, `next_holy_day`, `next_naw_ruz`, and `next_day_with_events`
//! (and their `previous_*` forms) find nearby observances, returning `Result`
//! and failing past the [supported range](#supported-years-and-confirmation).
//!
//! To list observances over a month or range, use the [`BahaiEvent`] constructors:
//!
//! ```rust
//! use badi_date::prelude::*;
//!
//! let naw_ruz = BadiDate::naw_ruz(183)?;
//! let events = naw_ruz.events();
//! assert!(events.contains(&BahaiEvent::Feast));
//! assert!(events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)));
//! assert!(naw_ruz.is_work_suspended());
//! assert_eq!(naw_ruz.next_holy_day()?, BadiDate::new(183, BadiMonth::Jalal, 13)?);
//!
//! // Every date in March 2026 (Gregorian) that has an observance:
//! let march = BahaiEvent::in_gregorian_month(2026, 3)?;
//! assert!(march.iter().any(|(date, events)| {
//!     *date == naw_ruz && events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz))
//! }));
//!
//! // Every date with an observance in a Badí‘ month, or in an inclusive range:
//! let qawl = BahaiEvent::in_month(183, BadiMonth::Qawl)?;
//! assert_eq!(qawl[0].0, BadiDate::new(183, BadiMonth::Qawl, 1)?);
//! assert!(BahaiEvent::between(naw_ruz, naw_ruz.next_day()?).len() >= 1);
//! # Ok::<(), badi_date::Error>(())
//! ```
//!
//! For the dates of a specific Holy Day in a specific year, [`BahaiHolyDay`]
//! also offers [`BahaiHolyDay::badi_date`] and [`BahaiHolyDay::gregorian_date`].
//!
//! ## Arithmetic and iteration
//!
//! Add and subtract Jiff's `ToSpan` units (`1.day()`, `1.month()`, `1.year()`).
//! Units are read in **Badí‘ calendar units** unless the method name includes
//! `gregorian`:
//!
//! - **Day and week:** one day, or seven days. Days of [Ayyám-i-Há](guide::calendar#ayyám-i-há) count.
//! - **Month:** the same day of the next of the [19 months](guide::calendar#the-19-months), passing
//!   over Ayyám-i-Há. A month after Ayyám-i-Há is ‘Alá’; a month back from
//!   Ayyám-i-Há is Mulk.
//! - **Year:** the same day of the next year. For example, 5 Ayyám-i-Há becomes
//!   4 Ayyám-i-Há when moving into a year with only four intercalary days.
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::ToSpan;
//!
//! let mulk = BadiDate::new(183, BadiMonth::Mulk, 10)?;
//! assert_eq!(mulk + 1.month(), BadiDate::new(183, BadiMonth::Ala, 10)?);
//! assert_eq!(
//!     mulk.checked_add_gregorian(1.month())?,
//!     BadiDate::new(183, BadiMonth::Ala, 15)?,
//! );
//! # Ok::<(), badi_date::Error>(())
//! ```
//!
//! [Smaller units](BadiDateLike#adding-and-subtracting) differ by type: on a
//! `BadiDateTime` without a location, an hour span rolls the date at 18:00, and
//! on a `BadiMoment` a day or month span lands the same fraction of the way
//! from day start to end. `checked_add` / `checked_sub` (and their `gregorian`
//! forms) return [`Error`] outside 1–1155 BE, where `+` and `-` panic.
//!
//! On a [`BadiMoment`], hours and minutes are exact elapsed time. This example
//! starts one minute before the sunset that begins Naw-Rúz in Nairobi. Adding
//! one minute crosses into the new Badí‘ day:
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::{ToSpan, tz};
//!
//! let nairobi = Location::new(
//!     Coordinates::new(-1.2921, 36.8219)?,
//!     tz::get!("Africa/Nairobi"),
//! );
//! let naw_ruz = BadiDate::naw_ruz(184)?;
//! let before_sunset = naw_ruz.start(&nairobi).checked_sub(1.minute())?;
//! assert_eq!(
//!     before_sunset.badi_date(),
//!     BadiDate::new(183, BadiMonth::Ala, 19)?,
//! );
//!
//! // `+` panics if the result is outside the supported years.
//! let after_sunset = &before_sunset + 1.minute();
//! assert_eq!(after_sunset.badi_date(), naw_ruz);
//!
//! // `checked_add` returns a Result instead, so you can handle the error.
//! let checked_sunset = before_sunset.checked_add(1.minute())?;
//! assert_eq!(checked_sunset, after_sunset);
//! # Ok::<(), badi_date::Error>(())
//! ```
//!
//! [`BadiDateLike::series`] steps from the starting value by a period (calculated
//! from the start each time, not accumulated). Use [`BadiDate::iter_days`] or
//! `next_day` / `previous_day` for day-by-day iteration:
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::ToSpan;
//!
//! let start = BadiDate::naw_ruz(185)?;
//! let forward: Vec<_> = start.series(1.month()).take(3).collect();
//! assert_eq!(forward, [
//!     start,
//!     BadiDate::new(185, BadiMonth::Jalal, 1)?,
//!     BadiDate::new(185, BadiMonth::Jamal, 1)?,
//! ]);
//!
//! let backward: Vec<_> = start.series(-1.day()).take(2).collect();
//! assert_eq!(backward, [start, BadiDate::new(184, BadiMonth::Ala, 19)?]);
//! # Ok::<(), badi_date::Error>(())
//! ```
//!
//! ## Scheduling a local time
//!
//! A Badí‘ date [starts at one local sunset and ends at the next](guide::calendar#the-day),
//! so it is not always 24 hours long. A wall-clock time on that date can happen
//! once, twice, or never:
//!
//! - **Shifting sunset:** in spring, sunset is later each day (a time between
//!   19:00 today and 19:02 tomorrow occurs twice); in autumn, earlier (it may not
//!   occur at all).
//! - **Daylight saving time** removes an hour in spring and repeats one in autumn.
//! - **A repeated civil date** (a backward date-line change) can make a time near
//!   sunset occur three times.
//!
//! Because of this, combining a date and a clock time with a place returns
//! [`LocalMoments`]: call [`BadiDate::and_time`] then
//! [`BadiDateTime::and_location`], or use the shorthand
//! [`Location::at`] (`location.at(year, month, day, time)`). Use
//! [`LocalMoments::one`] when you expect exactly one match, or
//! [`LocalMoments::earliest`] and [`LocalMoments::latest`] to pick one among
//! several:
//!
//! ```rust
//! use badi_date::prelude::*;
//! use jiff::{civil::{Date, Time}, tz};
//!
//! let sao_paulo = Location::new(
//!     Coordinates::new(-23.5505, -46.6333)?,
//!     tz::get!("America/Sao_Paulo"),
//! );
//! let naw_ruz = BadiDate::naw_ruz(184)?;
//! let seven_pm = Time::new(19, 0, 0, 0)?;
//! let moments = naw_ruz.and_time(seven_pm).and_location(&sao_paulo)?;
//!
//! // In São Paulo, 19:00 falls on the opening evening of Naw-Rúz.
//! let meeting = moments.one().expect("one meeting time on this date");
//! assert_eq!(meeting.zoned_date_time().date(), Date::new(2027, 3, 20)?);
//! # Ok::<(), badi_date::Error>(())
//! ```
//!
//! ## Edge cases
//!
//! - **Skipped dates.** Samoa skipped 30 December 2011. The Badí‘ date
//!   ending on that day never occurred there. Moving a [`BadiMoment`] to
//!   a skipped date takes it to the next date observed there.
//! - **Before a location had a clock.** For dates before an Antarctic
//!   station opened, for example, the crate uses the station's first
//!   standard time.
//! - **Leap seconds.** Leap second `60` becomes `59` when read from text
//!   or JavaScript Object Notation (JSON), and also when converted from Chrono.
//! - **Sunset after midnight.** The crate does not represent a sunset after
//!   midnight. In Fairbanks, Alaska, for example, the Sun sets around 00:48
//!   in late June. The Badí‘ day there begins at a fixed clock time.
//!
//! ## Formatting and parsing
//!
//! **Custom formatting and parsing with the [`format` module](crate::format) require
//! the optional [`unstable-format`](#cargo-features) feature.** Enable it with
//! `cargo add badi-date@0.3 --features unstable-format`. The plain `Display` and
//! `str::parse` forms of [`BadiDate`] and [`BadiDateTime`] need no feature.
//!
//! [`BadiDate`] formats as `YYY-MM-DD` — year zero-padded to at least 3 digits
//! (4 digits from year 1000 BE), and month `00` for
//! [Ayyám-i-Há](guide::calendar#ayyám-i-há) — for example `"183-14-05"` (5 Qawl 183)
//! or `"183-00-05"` (5 Ayyám-i-Há 183). `str::parse` reads it back, also with an
//! unpadded month or day such as `"183-14-5"`. [`BadiDateTime`] formats as the date,
//! `T`, and the Jiff clock time, such as `"183-14-05T19:00:00"`, and parses that
//! form too.
//!
//! [`BadiMoment`] needs the `unstable-format` feature for both, as its text form
//! may change. It prints and parses as the whole moment with its location:
//!
//! ```rust
//! # #[cfg(feature = "unstable-format")]
//! # {
//! use badi_date::prelude::*;
//!
//! let text = "184-14-01T19:00:00-05:00[America/Lima](12.0464S,77.0428W)";
//! let feast: BadiMoment = text.parse()?;
//! assert_eq!(feast.badi_date(), BadiDate::new(184, BadiMonth::Qawl, 1)?);
//! assert_eq!(feast.to_string(), text);
//! # }
//! # Ok::<(), badi_date::Error>(())
//! ```
//!
//! [`BadiMoment`] explains each part. [`Coordinates`] need the feature too: on
//! their own, they print and parse as in the moment's text, and `{:#}` prints
//! them for people, such as `12.04640° S, 77.04280° W`.
//!
//! Without the feature, print a moment's Badí‘ date and clock time with
//! [`local()`](BadiMoment::local), or its Gregorian ones with
//! [`zoned_date_time()`](BadiMoment::zoned_date_time). With the feature, you can
//! also format a moment with `BadiMoment::format` and a `MomentFormat` from the
//! `format` module.
//!
//! With the [`unstable-format`](#cargo-features) feature, format and parse dates
//! and date-times, and format moments, in English or Arabic. Custom `strptime`
//! parsing is available for [`BadiDate`] and [`BadiDateTime`], but is **not yet
//! implemented for [`BadiMoment`]**:
//!
//! ```rust
//! # #[cfg(feature = "unstable-format")]
//! # {
//! use badi_date::format::DateFormat;
//! use badi_date::langid;
//! use badi_date::prelude::*;
//!
//! let date = BadiDate::new(183, BadiMonth::Qawl, 5)?;
//! assert_eq!(date.format(&DateFormat::DAY_MONTH_YEAR).to_string(), "5 Qawl 183");
//! assert_eq!(
//!     BadiDate::strptime(&DateFormat::DAY_MONTH_YEAR, "5 Qawl 183")?,
//!     date,
//! );
//!
//! let format = DateFormat::parse("%A, %-d %B (%=B) %Y")?;
//! assert_eq!(
//!     date.format(&format).to_string(),
//!     "Istiqlál, 5 Qawl (Speech) 183"
//! );
//! assert_eq!(
//!     date.format_localized(&format, &langid!("ar")).to_string(),
//!     "استقلال, 5 قول (قول) 183"
//! );
//! # }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The [`format` module](crate::format) lists all format codes and constants.
//!
//! **Known limitations.** Numeral localization is a work in progress: both
//! formatting and parsing use Latin digits (`0`–`9`) only, in every
//! language, including Arabic.
//!
//! ## Errors and validation
//!
//! Fallible constructors and methods return `Result` with the crate's [`Error`]
//! type; methods that may find nothing return `Option` (or `Result<Option<_>>`
//! for solar lookups). In a `const` context, `BadiDate::constant` and
//! `Coordinates::constant` panic at compile time on invalid values.
//!
//! ## Supported years and confirmation
//!
//! Naw-Rúz and the Birth of the Báb come from a precomputed table
//! [generated and checked by a published tool](guide::dates), so date lookup
//! does no astronomical calculations at run time (the Birth of Bahá’u’lláh is
//! the next day, and Ayyám-i-Há fills the days to the next Naw-Rúz).
//!
//! | Years | Dates used by the crate | `date.is_confirmed()` |
//! |---|---|---|
//! | 1–171 BE | The fixed Gregorian dates [observed in the West](guide::calendar#how-the-dates-are-set). | `true` |
//! | 172–221 BE (2015–2064) | Every date matches the [Bahá’í World Centre table](https://www.bahai.org/action/devotional-life/calendar). | `true` |
//! | 222–1155 BE | Calculated by the same rules and unconfirmed; if a date changes, the World Centre publishes it. | `false` |
//!
//! The last supported year is **1155 BE**, ending at [Naw-Rúz](guide::calendar#naw-rúz)
//! in March 2999 because `solar-positioning`'s ΔT (the correction for Earth's
//! uneven rotation) and the Moon theory stop at the start of 3000. Dates outside
//! 1–1155 BE return [`Error::DateNotSupported`] from fallible methods.
//!
//! # Runnable examples
//!
//! In a clone of the repository, run
//! `cargo run --example badi_calendar -- Asia/Kolkata` to print this year's
//! [calendar](https://docs.rs/crate/badi-date/latest/source/examples/badi_calendar.rs).
//! The example uses sunset in the time zone's main city to highlight today.
//!
//! Other programs in the [`examples`](https://docs.rs/crate/badi-date/latest/source/examples/)
//! directory run with `cargo run --example <name>`:
//!
//! - [`gregorian_calendar`](https://docs.rs/crate/badi-date/latest/source/examples/gregorian_calendar.rs):
//!   print the current Gregorian year with Bahá’í events and today highlighted.
//! - [`clock_time_on_date`](https://docs.rs/crate/badi-date/latest/source/examples/clock_time_on_date.rs):
//!   find a clock time that occurs twice or never in Istanbul.
//! - [`date_never_happens`](https://docs.rs/crate/badi-date/latest/source/examples/date_never_happens.rs):
//!   see what happens when a place crosses the International Date Line.
//! - [`clock_regions_geojson`](https://docs.rs/crate/badi-date/latest/source/examples/clock_regions_geojson.rs):
//!   export clock regions as GeoJSON for a map.
//! - [`latitude_day_lengths`](https://docs.rs/crate/badi-date/latest/source/examples/latitude_day_lengths.rs):
//!   compare sunrise, sunset, and day and night length at 30°, 60°, and 66°
//!   north (default) or at latitudes, ranges, and a year you pass.
//!
//! # Cargo features
//!
//! All features are optional. The crate uses Jiff's bundled
//! [IANA time zone database](https://www.iana.org/time-zones) for named zones.
//!
//! - **`serde`** enables serialization and deserialization for the crate's
//!   types and for dependencies that support it, including Jiff. See the
//!   [`serde` module](crate::serde) for JSON shapes and other Badí‘ libraries'
//!   formats.
//! - **`unstable-format`** enables [formatting and parsing](crate::format)
//!   in English and Arabic, and printing and parsing a [`BadiMoment`] and
//!   [`Coordinates`]. The format codes and these text forms may change.
//! - **`chrono-compat`** enables [conversions](crate::chrono_compat)
//!   to and from Chrono and Chrono-Tz. Both are
//!   [deprecated and no longer maintained](guide::migration_0_3#why-jiff).
//!
//! ## Serialization with Serde
//!
//! Enable `serde` (`cargo add badi-date@0.3 --features serde`) and add `serde_json`
//! to serialize to JSON: `BadiDate` serializes as `"184-14-05"` and `BadiMonth` as
//! `"Jalal"`. The [`serde` module](crate::serde) lists the JSON shape of every type
//! that can be saved, `BadiMoment`'s saved fields, and other Badí‘ libraries' date
//! formats.
//!
//! # Development
//!
//! The minimum supported Rust version is **1.90**. Tests run on current stable Rust.
//!
//! # Further reading
//!
//! View [today's Badí‘ date](https://www.badi-calendar.com/today) or learn
//! more about the Bahá’í Faith at [bahai.org](https://www.bahai.org).
//!
//! This library is unofficial and has no endorsement from any Bahá’í institution.
//!
#![warn(missing_docs)]

/// Language tags for names, from ICU4X: build one with
/// `langid!("en")`, or parse one from text.
pub use icu_locale_core::{LanguageIdentifier, langid};

#[cfg(feature = "chrono-compat")]
pub mod chrono_compat;

pub use arithmetic::BadiArithmetic;
pub use badi_cycle::BadiCycle;
pub use badi_date::BadiDate;
pub use badi_date_like::{BadiDateLike, BadiDateSeries};
pub use badi_date_time::BadiDateTime;
pub use badi_moment::{BadiMoment, BadiMomentSeries};
pub use badi_month::BadiMonth;
pub use badi_weekday::BadiWeekday;
pub use bahai_holy_day::BahaiHolyDay;
pub use clock_regions::ClockRegion;
pub use commemoration::{Commemoration, CommemorationRule};
pub use coordinates::Coordinates;
pub use error::Error;
pub use events::BahaiEvent;
pub use local_moments::LocalMoments;
pub use location::Location;
pub use names::Named;
pub use year_name::YearName;

mod arithmetic;
mod badi_cycle;
mod badi_date;
mod badi_date_like;
mod badi_date_time;
mod badi_moment;
mod badi_month;
mod badi_weekday;
mod badi_year;
mod bahai_holy_day;
mod clock_regions;
mod commemoration;
mod coordinates;
mod error;
mod events;
#[cfg(feature = "unstable-format")]
pub mod format;
pub mod guide;
mod local_moments;
mod location;
mod names;
pub mod prelude;
#[cfg(feature = "serde")]
pub mod serde;
mod sun;
#[cfg(test)]
mod test_support;
mod year_name;
mod year_table;
mod zone_locations;
