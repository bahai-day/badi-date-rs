//! Shared by the tests: the World Centre table, dates and moments from text,
//! locations, the sweep cases, and minutes around sunset.

use jiff::{SignedDuration, Span, Timestamp, civil::Date};

use crate::{BadiDate, BadiMoment, BadiMonth, Coordinates, Error, Location};

pub fn days(days: u64) -> Span {
    Span::new().days(days as i64)
}

pub fn date(year: u16, month: BadiMonth, day: u16) -> BadiDate {
    BadiDate::new(year, month, day).unwrap()
}

/// [`date`], with the month's number.
pub fn date_numbered(year: u16, month: u8, day: u16) -> BadiDate {
    date(year, BadiMonth::try_from(month).unwrap(), day)
}

/// A Gregorian day, from `YYYY-MM-DD`.
pub fn gregorian(day: &str) -> Date {
    day.parse().unwrap()
}

/// The Badí‘ date that ends on a Gregorian day (`YYYY-MM-DD`).
pub fn ending(day: &str) -> BadiDate {
    BadiDate::try_from(gregorian(day)).unwrap()
}

/// A moment, from a date, time and offset from UTC, such as
/// `2026-03-20T21:00:00-03:00`.
pub fn moment(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// `found` is within a minute of `usno`, a time from the US Naval
/// Observatory (<https://aa.usno.navy.mil/api/rstt/oneday>), which rounds to
/// the minute. `usno` is text for [`moment`].
#[track_caller]
pub fn near_usno(found: Timestamp, usno: &str) {
    let gap = (found - moment(usno)).abs();
    assert!(
        gap <= SignedDuration::from_mins(1),
        "{found}, {gap} from USNO's {usno}"
    );
}

/// One year of the World Centre table (`docs/sources/README.md`): the Gregorian
/// days on which each date ends.
pub struct OfficialYear {
    pub year: u16,
    pub naw_ruz: Date,
    pub birth_bab: Date,
    pub birth_bahaullah: Date,
    pub ayyamiha_start: Date,
    pub ayyamiha_end: Date,
}

/// The World Centre table for 172–221 BE.
pub fn official_years() -> Vec<OfficialYear> {
    let mut lines = include_str!("../tests/data/world-centre-dates-172-221.tsv")
        .lines()
        .skip_while(|line| line.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("year\tnaw_ruz\tbirth_bab\tbirth_bahaullah\tayyamiha_start\tayyamiha_end")
    );
    lines
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            OfficialYear {
                year: cols[0].parse().unwrap(),
                naw_ruz: gregorian(cols[1]),
                birth_bab: gregorian(cols[2]),
                birth_bahaullah: gregorian(cols[3]),
                ayyamiha_start: gregorian(cols[4]),
                ayyamiha_end: gregorian(cols[5]),
            }
        })
        .collect()
}

pub fn location(latitude: f64, longitude: f64, tz: jiff::tz::TimeZone) -> Location {
    Location::new(Coordinates::new(latitude, longitude).unwrap(), tz)
}

/// Large cities on every inhabited continent, where the day begins at an
/// ordinary evening sunset.
pub fn cities() -> Vec<(&'static str, Location)> {
    use jiff::tz::get;
    vec![
        ("Lagos", location(6.5244, 3.3792, get!("Africa/Lagos"))),
        (
            "Nairobi",
            location(-1.2921, 36.8219, get!("Africa/Nairobi")),
        ),
        (
            "Johannesburg",
            location(-26.2041, 28.0473, get!("Africa/Johannesburg")),
        ),
        ("Mumbai", location(19.0760, 72.8777, get!("Asia/Kolkata"))),
        (
            "Singapore",
            location(1.3521, 103.8198, get!("Asia/Singapore")),
        ),
        ("Tokyo", location(35.6895, 139.6917, get!("Asia/Tokyo"))),
        ("London", location(51.5074, -0.1278, get!("Europe/London"))),
        ("Berlin", location(52.5200, 13.4050, get!("Europe/Berlin"))),
        (
            "Mexico City",
            location(19.4326, -99.1332, get!("America/Mexico_City")),
        ),
        (
            "São Paulo",
            location(-23.5505, -46.6333, get!("America/Sao_Paulo")),
        ),
        (
            "Vancouver",
            location(49.2827, -123.1207, get!("America/Vancouver")),
        ),
        (
            "Auckland",
            location(-36.8485, 174.7633, get!("Pacific/Auckland")),
        ),
    ]
}

/// [`cities`], and every place in [`case_places`]: the far north and south,
/// and clocks that changed or have an uneven offset.
pub fn world() -> Vec<(&'static str, Location)> {
    let mut places = cities();
    places.extend(
        case_places()
            .into_iter()
            .map(|(name, place, _)| (name, place)),
    );
    places
}

/// Locations and the Gregorian days whose Badí‘ dates are swept.
pub fn cases() -> Vec<(&'static str, Location, &'static str)> {
    case_places()
        .into_iter()
        .flat_map(|(name, place, days)| {
            days.iter()
                .map(move |day| (name, place.clone(), *day))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Each location of [`cases`], with its days. The clock changes are from
/// Jiff's time zone data.
fn case_places() -> Vec<(&'static str, Location, &'static [&'static str])> {
    use jiff::tz::{TimeZone, get};
    vec![
        // Sunsets getting later, and earlier. Daylight saving begins (02:00
        // skipped) and ends (01:00 repeated).
        (
            "Littleton",
            location(39.613319, -105.016647, get!("America/Denver")),
            &[
                "2026-04-28",
                "2026-09-27",
                "2026-03-08",
                "2026-11-01",
                "2026-12-21",
                "2027-03-14",
                "2027-11-07",
            ],
        ),
        // Iran's clocks skipped midnight as daylight saving began, the night
        // after Naw-Rúz 173 (20 March 2016), 177 (20 March 2020) and 179
        // (21 March 2022); it last ended on 21 September 2022.
        (
            "Ṭihrán",
            Location::TEHRAN,
            &[
                "2026-03-21",
                "2016-03-20",
                "2016-03-21",
                "2020-03-20",
                "2020-03-21",
                "2022-03-21",
                "2022-03-22",
                "2022-09-22",
            ],
        ),
        // Southern hemisphere, with its daylight-saving changes.
        (
            "Sydney",
            location(-33.8688, 151.2093, get!("Australia/Sydney")),
            &[
                "2026-04-05",
                "2026-10-04",
                "2026-12-21",
                "2028-04-02",
                "2028-10-01",
            ],
        ),
        (
            "Quito",
            location(-0.1807, -78.4678, get!("America/Guayaquil")),
            &["2026-06-21", "2029-03-20"],
        ),
        // Beyond 60°. Alaska and Finland at 18:00 standard time, 19:00 in
        // summer, also on the days the clocks change; Finland at sunset
        // around ‘Alá’ (2–20 March 2027). Norway at 18:00.
        (
            "Fairbanks",
            location(64.8378, -147.7164, get!("America/Anchorage")),
            &["2026-06-22", "2026-12-21", "2026-03-08", "2026-11-01"],
        ),
        (
            "Helsinki",
            location(60.1699, 24.9384, get!("Europe/Helsinki")),
            &[
                "2026-06-21",
                "2027-03-02",
                "2027-03-21",
                "2026-03-29",
                "2026-10-25",
            ],
        ),
        (
            "Tromsø",
            location(69.6492, 18.9553, get!("Europe/Oslo")),
            &["2026-06-21", "2026-03-20"],
        ),
        // Outside the regions beyond 60°: 18:00, with and without a sunset.
        (
            "Murmansk",
            location(68.9585, 33.0827, get!("Europe/Moscow")),
            &["2026-03-20", "2026-06-21"],
        ),
        // Far from the zone's meridian: solar noon near 15:00 on the clock.
        (
            "Kashgar",
            location(39.4704, 75.9898, get!("Asia/Shanghai")),
            &["2026-06-21"],
        ),
        // Daylight saving at midnight (Santiago), of 30 minutes (Lord Howe
        // Island), and of two hours beyond 60° S (Troll); NZ time beyond
        // 60° S (McMurdo).
        (
            "Santiago",
            location(-33.4489, -70.6693, get!("America/Santiago")),
            &["2026-04-05", "2026-09-06"],
        ),
        (
            "Lord Howe",
            location(-31.5553, 159.0821, get!("Australia/Lord_Howe")),
            &["2026-04-05", "2026-10-04"],
        ),
        (
            "Troll",
            location(-72.0117, 2.5350, get!("Antarctica/Troll")),
            &["2026-03-29", "2026-10-25"],
        ),
        (
            "McMurdo",
            location(-77.8463, 166.6682, get!("Antarctica/McMurdo")),
            &["2026-04-05", "2026-09-27"],
        ),
        // The open Arctic Ocean, on UTC.
        (
            "Arctic Ocean",
            location(85.0, 0.0, TimeZone::UTC),
            &["2026-06-21", "2026-12-21"],
        ),
        // Morocco moves its clock back an hour for Ramadan: 15 February to
        // 22 March 2026, and back on 14 March 2027, during the Fast.
        (
            "Casablanca",
            location(33.5731, -7.5898, get!("Africa/Casablanca")),
            &["2026-02-15", "2026-03-22", "2027-03-14"],
        ),
        // Kazakhstan went from UTC+6 to UTC+5 at midnight on 1 March 2024,
        // as 1 ‘Alá’ 180 began: 23:00 came twice.
        (
            "Almaty",
            location(43.2220, 76.8512, get!("Asia/Almaty")),
            &["2024-02-29", "2024-03-01"],
        ),
        // Daylight saving at midnight: Egypt (last Friday of April, last
        // Thursday of October at 24:00), Cuba, Lebanon.
        (
            "Cairo",
            location(30.0444, 31.2357, get!("Africa/Cairo")),
            &["2026-04-24", "2026-10-29", "2026-10-30"],
        ),
        (
            "Havana",
            location(23.1136, -82.3666, get!("America/Havana")),
            &["2026-03-08"],
        ),
        (
            "Beirut",
            location(33.8938, 35.5018, get!("Asia/Beirut")),
            &["2026-03-29"],
        ),
        // Zones a quarter hour off: Chatham (UTC+12:45, daylight saving at
        // 02:45) and Kathmandu (UTC+5:45).
        (
            "Chatham",
            location(-43.9535, -176.5597, get!("Pacific/Chatham")),
            &["2026-04-05", "2026-09-27"],
        ),
        (
            "Kathmandu",
            location(27.7172, 85.324, get!("Asia/Kathmandu")),
            &["2026-03-20"],
        ),
        // Zones that moved by half an hour: Caracas (to UTC−4 at 02:30 on
        // 1 May 2016), Pyongyang (to UTC+8:30 at midnight on 15 August
        // 2015, back to UTC+9 at 23:30 on 4 May 2018).
        (
            "Caracas",
            location(10.4806, -66.9036, get!("America/Caracas")),
            &["2016-05-01"],
        ),
        (
            "Pyongyang",
            location(39.0392, 125.7625, get!("Asia/Pyongyang")),
            &["2015-08-14", "2015-08-15", "2018-05-04"],
        ),
        // Greenland beyond 60°, at 18:00: Nuuk moved to UTC−2 in 2023 and
        // took up daylight saving in 2024; Ittoqqortoormiit moved from
        // UTC−1 to UTC−2 as daylight saving began on 31 March 2024.
        (
            "Nuuk",
            location(64.1814, -51.6941, get!("America/Nuuk")),
            &["2023-03-25", "2023-10-28", "2024-03-30"],
        ),
        (
            "Ittoqqortoormiit",
            location(70.4853, -21.9667, get!("America/Scoresbysund")),
            &["2024-03-31"],
        ),
        // Tuba City keeps Navajo Nation time (daylight saving); Arizona
        // around it does not.
        (
            "Tuba City",
            location(36.135, -111.2399, get!("America/Denver")),
            &["2026-03-08"],
        ),
        // Whole days skipped by moving across the date line: Samoa on
        // 30 December 2011, going from UTC−10 to UTC+14, and Tokelau; Manila
        // on 31 December 1844 (1 BE, on local mean time); Kiritimati and
        // Kanton on 31 December 1994; Kwajalein on 21 August 1993.
        // Kiritimati has kept UTC+14 since.
        (
            "Apia",
            location(-13.8333, -171.7667, get!("Pacific/Apia")),
            &["2011-12-29", "2011-12-30", "2011-12-31"],
        ),
        (
            "Tokelau",
            location(-9.3803, -171.2188, get!("Pacific/Fakaofo")),
            &["2011-12-30"],
        ),
        (
            "Manila",
            location(14.5995, 120.9842, get!("Asia/Manila")),
            &["1844-12-30", "1844-12-31", "1845-01-01"],
        ),
        (
            "Kiritimati",
            location(1.8721, -157.4278, get!("Pacific/Kiritimati")),
            &["1994-12-30", "1994-12-31", "1995-01-01", "2026-03-20"],
        ),
        (
            "Kanton",
            location(-2.8106, -171.6810, get!("Pacific/Kanton")),
            &["1994-12-31"],
        ),
        (
            "Kwajalein",
            location(8.7167, 167.7333, get!("Pacific/Kwajalein")),
            &["1993-08-21"],
        ),
    ]
}

/// The Badí‘ date that ends on `day`, and its start and end at `location`.
pub fn day_at(location: &Location, day: &str) -> (BadiDate, Timestamp, Timestamp) {
    let date = ending(day);
    let start = date.start(location).zoned_date_time().timestamp();
    let end = date.end(location).unwrap().zoned_date_time().timestamp();
    (date, start, end)
}

/// A move of `from` gave `moved`: on `date`, between its sunsets, as far
/// through it as `from` is through its own date (rounded down to the
/// nanosecond), at the same location.
pub fn assert_moved(
    context: &str,
    from: &BadiMoment,
    moved: Result<BadiMoment, Error>,
    date: &BadiDate,
) {
    let moved = moved.unwrap_or_else(|error| panic!("{context}: {error}"));
    let location = from.location();
    let start = date.start(location).zoned_date_time().timestamp();
    let end = date.end(location).unwrap().zoned_date_time().timestamp();
    assert_eq!(moved.badi_date(), *date, "{context}");
    assert!(
        start <= moved.zoned_date_time().timestamp() && moved.zoned_date_time().timestamp() < end,
        "{context}: {} outside {start} to {end}",
        moved.zoned_date_time().timestamp()
    );
    // The share as fractions of each day, in floating point, not the
    // library's whole-nanosecond arithmetic. Rounded down to the
    // nanosecond, the moment is at most one nanosecond before the exact
    // share, never after it (with a hundredth of a nanosecond for
    // floating-point rounding).
    let nanoseconds = |delta: SignedDuration| delta.as_nanos() as f64;
    let from_start = from
        .badi_date()
        .start(location)
        .zoned_date_time()
        .timestamp();
    let from_end = from
        .badi_date()
        .end(location)
        .unwrap()
        .zoned_date_time()
        .timestamp();
    let share = nanoseconds(from.zoned_date_time().timestamp() - from_start)
        / nanoseconds(from_end - from_start);
    let exact = share * nanoseconds(end - start);
    let landed = nanoseconds(moved.zoned_date_time().timestamp() - start);
    assert!(
        exact - 1.01 <= landed && landed <= exact + 0.01,
        "{context}: landed {landed} ns into the date, the share is {exact}"
    );
    assert_eq!(moved.location(), location, "{context}");
}

/// Whole minutes from three hours before `around` to three hours after.
pub fn minutes_around(around: Timestamp) -> impl Iterator<Item = Timestamp> {
    let first = around - SignedDuration::from_hours(3);
    let first = first
        - SignedDuration::from_secs(first.as_second().rem_euclid(60))
        - SignedDuration::from_nanos(i64::from(first.subsec_nanosecond()));
    (0..=360).map(move |minute| first + SignedDuration::from_mins(minute))
}
