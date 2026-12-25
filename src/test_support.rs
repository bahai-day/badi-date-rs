//! Shared by the tests: the World Centre table, locations, the sweep cases,
//! and minutes around sunset ("Sweep tests" in docs/design.md).

use jiff::{
    SignedDuration, Span, Timestamp,
    civil::{Date, DateTime, Time},
    tz::{AmbiguousOffset, TimeZone},
};

use crate::{BadiDate, BadiDateError, BadiMoment, Coordinates, LocalMoments, Location};

pub fn days(days: u64) -> Span {
    Span::new().days(days as i64)
}

pub trait DateTestExt {
    fn from_ymd_opt(year: i32, month: u32, day: u32) -> Option<Date>;
    fn and_time(self, time: Time) -> DateTime;
    fn and_hms_opt(self, hour: u32, minute: u32, second: u32) -> Option<DateTime>;
    fn iter_days(self) -> Box<dyn Iterator<Item = Date>>;
}

impl DateTestExt for Date {
    fn from_ymd_opt(year: i32, month: u32, day: u32) -> Option<Date> {
        Date::new(year as i16, month as i8, day as i8).ok()
    }

    fn and_time(self, time: Time) -> DateTime {
        self.at(
            time.hour(),
            time.minute(),
            time.second(),
            time.subsec_nanosecond(),
        )
    }

    fn and_hms_opt(self, hour: u32, minute: u32, second: u32) -> Option<DateTime> {
        Some(self.and_time(Time::from_hms_opt(hour, minute, second)?))
    }

    fn iter_days(self) -> Box<dyn Iterator<Item = Date>> {
        Box::new(std::iter::successors(Some(self), |day| day.tomorrow().ok()))
    }
}

pub trait TimeTestExt {
    fn from_hms_opt(hour: u32, minute: u32, second: u32) -> Option<Time>;
    fn from_hms_nano_opt(hour: u32, minute: u32, second: u32, nano: u32) -> Option<Time>;
    #[cfg(feature = "unstable-format")]
    fn from_hms_milli_opt(hour: u32, minute: u32, second: u32, milli: u32) -> Option<Time>;
    fn parse_from_str(text: &str, format: &str) -> Option<Time>;
}

impl TimeTestExt for Time {
    fn from_hms_opt(hour: u32, minute: u32, second: u32) -> Option<Time> {
        Self::from_hms_nano_opt(hour, minute, second, 0)
    }

    fn from_hms_nano_opt(hour: u32, minute: u32, second: u32, nano: u32) -> Option<Time> {
        Time::new(hour as i8, minute as i8, second as i8, nano as i32).ok()
    }

    #[cfg(feature = "unstable-format")]
    fn from_hms_milli_opt(hour: u32, minute: u32, second: u32, milli: u32) -> Option<Time> {
        Self::from_hms_nano_opt(hour, minute, second, milli * 1_000_000)
    }

    fn parse_from_str(text: &str, format: &str) -> Option<Time> {
        assert_eq!(format, "%H:%M");
        let (hour, minute) = text.split_once(':')?;
        Self::from_hms_opt(hour.parse().ok()?, minute.parse().ok()?, 0)
    }
}

pub trait TimeZoneTestExt {
    fn at_ymd_hms(
        &self,
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
    ) -> Result<Timestamp, BadiDateError>;

    fn resolve_local(&self, civil: &DateTime) -> LocalMoments<Timestamp>;
}

impl TimeZoneTestExt for TimeZone {
    fn at_ymd_hms(
        &self,
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
    ) -> Result<Timestamp, BadiDateError> {
        let date = Date::from_ymd_opt(year, month, day).ok_or(BadiDateError::DateNotSupported)?;
        let time =
            Time::from_hms_opt(hour, minute, second).ok_or(BadiDateError::DateNotSupported)?;
        self.to_timestamp(date.and_time(time))
            .map_err(|_| BadiDateError::DateNotSupported)
    }

    fn resolve_local(&self, civil: &DateTime) -> LocalMoments<Timestamp> {
        let at = |offset: jiff::tz::Offset| {
            offset
                .to_timestamp(*civil)
                .expect("test local times must fit Jiff's timestamp range")
        };
        match self.to_ambiguous_timestamp(*civil).offset() {
            AmbiguousOffset::Unambiguous { offset } => LocalMoments::One(at(offset)),
            AmbiguousOffset::Gap { .. } => LocalMoments::None,
            AmbiguousOffset::Fold { before, after } => {
                let first = at(before);
                let second = at(after);
                if first <= second {
                    LocalMoments::Two {
                        earlier: first,
                        later: second,
                    }
                } else {
                    LocalMoments::Two {
                        earlier: second,
                        later: first,
                    }
                }
            }
        }
    }
}

pub trait TimestampTestExt {
    fn second(&self) -> u32;
    fn nanosecond(&self) -> u32;
    fn time(&self) -> Time;
}

impl TimestampTestExt for Timestamp {
    fn second(&self) -> u32 {
        self.as_second().rem_euclid(60) as u32
    }

    fn nanosecond(&self) -> u32 {
        self.subsec_nanosecond() as u32
    }

    fn time(&self) -> Time {
        self.to_zoned_datetime(TimeZone::UTC).time()
    }
}

pub trait LocalMomentsTestExt<T> {
    fn unwrap(self) -> T;
}

impl<T> LocalMomentsTestExt<T> for LocalMoments<T> {
    fn unwrap(self) -> T {
        match self {
            Self::One(moment) => moment,
            _ => panic!("expected one local moment"),
        }
    }
}

pub trait ZonedTestExt {
    fn with_timezone(&self, time_zone: &TimeZone) -> Timestamp;
}

impl ZonedTestExt for Timestamp {
    fn with_timezone(&self, _time_zone: &TimeZone) -> Timestamp {
        *self
    }
}

impl ZonedTestExt for jiff::ZonedDateTime {
    fn with_timezone(&self, _time_zone: &TimeZone) -> Timestamp {
        self.timestamp()
    }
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
    let mut lines = include_str!("../docs/sources/bahai-org-dates-172-221.tsv").lines();
    assert_eq!(
        lines.next(),
        Some("year\tnaw_ruz\tbirth_bab\tbirth_bahaullah\tayyamiha_start\tayyamiha_end")
    );
    lines
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            let date = |col: usize| cols[col].parse::<Date>().unwrap();
            OfficialYear {
                year: cols[0].parse().unwrap(),
                naw_ruz: date(1),
                birth_bab: date(2),
                birth_bahaullah: date(3),
                ayyamiha_start: date(4),
                ayyamiha_end: date(5),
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

/// [`cities`], and every place in [`cases`]: the far north and south, odd
/// clocks, and places far from their zone.
pub fn world() -> Vec<(&'static str, Location)> {
    let mut places = cities();
    for (name, place, _) in cases() {
        if places.iter().all(|(_, seen)| *seen != place) {
            places.push((name, place));
        }
    }
    places
}

/// Locations and the Gregorian days whose Badí‘ dates are swept.
pub fn cases() -> Vec<(&'static str, Location, &'static str)> {
    let littleton = location(39.613319, -105.016647, jiff::tz::get!("America/Denver"));
    let sydney = location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney"));
    let ship = location(-55.0, -100.0, jiff::tz::get!("Etc/GMT+2"));
    let fairbanks = location(64.8378, -147.7164, jiff::tz::get!("America/Anchorage"));
    let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
    let murmansk = location(68.9585, 33.0827, jiff::tz::get!("Europe/Moscow"));
    let tromso = location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"));
    let apia = location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia"));
    let santiago = location(-33.4489, -70.6693, jiff::tz::get!("America/Santiago"));
    let lord_howe = location(-31.5553, 159.0821, jiff::tz::get!("Australia/Lord_Howe"));
    let troll = location(-72.0117, 2.5350, jiff::tz::get!("Antarctica/Troll"));
    let mcmurdo = location(-77.8463, 166.6682, jiff::tz::get!("Antarctica/McMurdo"));
    let far_from_zone = location(51.5074, -0.1278, jiff::tz::get!("America/Chicago"));
    let casablanca = location(33.5731, -7.5898, jiff::tz::get!("Africa/Casablanca"));
    let almaty = location(43.2220, 76.8512, jiff::tz::get!("Asia/Almaty"));
    let cairo = location(30.0444, 31.2357, jiff::tz::get!("Africa/Cairo"));
    let chatham = location(-43.9535, -176.5597, jiff::tz::get!("Pacific/Chatham"));
    let pyongyang = location(39.0392, 125.7625, jiff::tz::get!("Asia/Pyongyang"));
    let nuuk = location(64.1814, -51.6941, jiff::tz::get!("America/Nuuk"));
    let manila = location(14.5995, 120.9842, jiff::tz::get!("Asia/Manila"));
    let kiritimati = location(1.8721, -157.4278, jiff::tz::get!("Pacific/Kiritimati"));
    vec![
        // Sunsets getting later, and earlier (the design's examples).
        ("Littleton", littleton.clone(), "2026-04-28"),
        ("Littleton", littleton.clone(), "2026-09-27"),
        // Daylight saving begins (02:00 skipped) and ends (01:00 repeated).
        ("Littleton", littleton.clone(), "2026-03-08"),
        ("Littleton", littleton.clone(), "2026-11-01"),
        ("Littleton", littleton.clone(), "2026-12-21"),
        ("Ṭihrán", Location::TEHRAN, "2026-03-21"),
        // Southern hemisphere, with its daylight-saving changes.
        ("Sydney", sydney.clone(), "2026-04-05"),
        ("Sydney", sydney.clone(), "2026-10-04"),
        ("Sydney", sydney.clone(), "2026-12-21"),
        (
            "Quito",
            location(-0.1807, -78.4678, jiff::tz::get!("America/Guayaquil")),
            "2026-06-21",
        ),
        // The sun sets after midnight on the clock: a ship keeping UTC−2.
        ("Ship", ship.clone(), "2026-12-21"),
        ("Ship", ship.clone(), "2026-12-22"),
        // Beyond 60°: Fairbanks (no rule found) at 18:00; Finland at 19:00
        // in summer, 18:00 in winter, sunset around ‘Alá (2–20 March 2027);
        // Norway at 18:00.
        ("Fairbanks", fairbanks.clone(), "2026-06-22"),
        ("Fairbanks", fairbanks.clone(), "2026-12-21"),
        ("Helsinki", helsinki.clone(), "2026-06-21"),
        ("Helsinki", helsinki.clone(), "2027-03-02"),
        ("Helsinki", helsinki.clone(), "2027-03-21"),
        ("Tromsø", tromso.clone(), "2026-06-21"),
        ("Tromsø", tromso.clone(), "2026-03-20"),
        // Outside the regions beyond 60°: 18:00, with and without a sunset.
        ("Murmansk", murmansk.clone(), "2026-03-20"),
        ("Murmansk", murmansk.clone(), "2026-06-21"),
        // Far from the zone's meridian: solar noon near 15:00 on the clock;
        // and a zone at UTC+14.
        (
            "Kashgar",
            location(39.4704, 75.9898, jiff::tz::get!("Asia/Shanghai")),
            "2026-06-21",
        ),
        (
            "Kiritimati",
            location(1.8721, -157.4278, jiff::tz::get!("Pacific/Kiritimati")),
            "2026-03-20",
        ),
        // Samoa skipped 30 December 2011, going from UTC−10 to UTC+14.
        ("Apia", apia.clone(), "2011-12-29"),
        ("Apia", apia.clone(), "2011-12-30"),
        ("Apia", apia.clone(), "2011-12-31"),
        // Ṭihrán's clocks skipped midnight the night after Naw-Rúz 177.
        ("Ṭihrán", Location::TEHRAN, "2020-03-20"),
        ("Ṭihrán", Location::TEHRAN, "2020-03-21"),
        // Daylight saving at midnight (Santiago), of 30 minutes (Lord Howe
        // Island), and of two hours beyond 60° S (Troll); NZ time beyond
        // 60° S (McMurdo).
        ("Santiago", santiago.clone(), "2026-04-05"),
        ("Santiago", santiago.clone(), "2026-09-06"),
        ("Lord Howe", lord_howe.clone(), "2026-04-05"),
        ("Lord Howe", lord_howe.clone(), "2026-10-04"),
        ("Troll", troll.clone(), "2026-03-29"),
        ("Troll", troll.clone(), "2026-10-25"),
        ("McMurdo", mcmurdo.clone(), "2026-04-05"),
        ("McMurdo", mcmurdo.clone(), "2026-09-27"),
        // On the days the clocks change: Fairbanks at 18:00 on the clock;
        // Europe/Helsinki at 18:00 standard time, 19:00 in daylight saving.
        ("Fairbanks", fairbanks.clone(), "2026-03-08"),
        ("Fairbanks", fairbanks.clone(), "2026-11-01"),
        ("Helsinki", helsinki.clone(), "2026-03-29"),
        ("Helsinki", helsinki.clone(), "2026-10-25"),
        // The open Arctic Ocean, on UTC.
        (
            "Arctic Ocean",
            location(85.0, 0.0, jiff::tz::TimeZone::UTC),
            "2026-06-21",
        ),
        (
            "Arctic Ocean",
            location(85.0, 0.0, jiff::tz::TimeZone::UTC),
            "2026-12-21",
        ),
        // A location far from its zone: London on Chicago's clock, where the
        // winter sunset falls before noon on the clock.
        (
            "London on Chicago time",
            far_from_zone.clone(),
            "2026-06-21",
        ),
        (
            "London on Chicago time",
            far_from_zone.clone(),
            "2026-12-21",
        ),
        // Clock changes from the time zone database (tzdata 2025b, as in
        // chrono-tz). Iran's daylight saving began at 24:00 the night after
        // Naw-Rúz 173 (20 March 2016) and 179 (21 March 2022), and last
        // ended on 21 September 2022.
        ("Ṭihrán", Location::TEHRAN, "2016-03-20"),
        ("Ṭihrán", Location::TEHRAN, "2016-03-21"),
        ("Ṭihrán", Location::TEHRAN, "2022-03-21"),
        ("Ṭihrán", Location::TEHRAN, "2022-03-22"),
        ("Ṭihrán", Location::TEHRAN, "2022-09-22"),
        // Morocco moves its clock back an hour for Ramadan: 15 February to
        // 22 March 2026, and back on 14 March 2027, during the Fast.
        ("Casablanca", casablanca.clone(), "2026-02-15"),
        ("Casablanca", casablanca.clone(), "2026-03-22"),
        ("Casablanca", casablanca.clone(), "2027-03-14"),
        // Kazakhstan went from UTC+6 to UTC+5 at midnight on 1 March 2024,
        // as 1 ‘Alá 180 began: 23:00 came twice.
        ("Almaty", almaty.clone(), "2024-02-29"),
        ("Almaty", almaty.clone(), "2024-03-01"),
        // Daylight saving at midnight: Egypt (last Friday of April, last
        // Thursday of October at 24:00), Cuba, Lebanon.
        ("Cairo", cairo.clone(), "2026-04-24"),
        ("Cairo", cairo.clone(), "2026-10-29"),
        ("Cairo", cairo.clone(), "2026-10-30"),
        (
            "Havana",
            location(23.1136, -82.3666, jiff::tz::get!("America/Havana")),
            "2026-03-08",
        ),
        (
            "Beirut",
            location(33.8938, 35.5018, jiff::tz::get!("Asia/Beirut")),
            "2026-03-29",
        ),
        // Zones a quarter hour off: Chatham (UTC+12:45, daylight saving at
        // 02:45) and Kathmandu (UTC+5:45).
        ("Chatham", chatham.clone(), "2026-04-05"),
        ("Chatham", chatham.clone(), "2026-09-27"),
        (
            "Kathmandu",
            location(27.7172, 85.324, jiff::tz::get!("Asia/Kathmandu")),
            "2026-03-20",
        ),
        // Zones that moved by half an hour: Caracas (to UTC−4 at 02:30 on
        // 1 May 2016), Pyongyang (to UTC+8:30 at midnight on 15 August
        // 2015, back to UTC+9 at 23:30 on 4 May 2018).
        (
            "Caracas",
            location(10.4806, -66.9036, jiff::tz::get!("America/Caracas")),
            "2016-05-01",
        ),
        ("Pyongyang", pyongyang.clone(), "2015-08-14"),
        ("Pyongyang", pyongyang.clone(), "2015-08-15"),
        ("Pyongyang", pyongyang.clone(), "2018-05-04"),
        // Greenland beyond 60°, at 18:00: Nuuk moved to UTC−2 in 2023 and
        // took up daylight saving in 2024; Ittoqqortoormiit moved from
        // UTC−1 to UTC−2 as daylight saving began on 31 March 2024.
        ("Nuuk", nuuk.clone(), "2023-03-25"),
        ("Nuuk", nuuk.clone(), "2023-10-28"),
        ("Nuuk", nuuk.clone(), "2024-03-30"),
        (
            "Ittoqqortoormiit",
            location(70.4853, -21.9667, jiff::tz::get!("America/Scoresbysund")),
            "2024-03-31",
        ),
        // One place, two clocks: Tuba City keeps Navajo Nation time
        // (daylight saving), Arizona around it does not.
        (
            "Tuba City",
            location(36.135, -111.2399, jiff::tz::get!("America/Denver")),
            "2026-03-08",
        ),
        (
            "Tuba City",
            location(36.135, -111.2399, jiff::tz::get!("America/Phoenix")),
            "2026-03-08",
        ),
        // Whole days skipped by moving across the date line: Manila on
        // 31 December 1844 (1 BE, on local mean time), Kiritimati and
        // Kanton on 31 December 1994, Kwajalein on 21 August 1993, Tokelau
        // on 30 December 2011.
        ("Manila", manila.clone(), "1844-12-30"),
        ("Manila", manila.clone(), "1844-12-31"),
        ("Manila", manila.clone(), "1845-01-01"),
        ("Kiritimati", kiritimati.clone(), "1994-12-30"),
        ("Kiritimati", kiritimati.clone(), "1994-12-31"),
        ("Kiritimati", kiritimati.clone(), "1995-01-01"),
        (
            "Kanton",
            location(-2.8106, -171.6810, jiff::tz::get!("Pacific/Kanton")),
            "1994-12-31",
        ),
        (
            "Kwajalein",
            location(8.7167, 167.7333, jiff::tz::get!("Pacific/Kwajalein")),
            "1993-08-21",
        ),
        (
            "Tokelau",
            location(-9.3803, -171.2188, jiff::tz::get!("Pacific/Fakaofo")),
            "2011-12-30",
        ),
    ]
}

/// The Badí‘ date that ends on `day`, and its start and end at `location`.
pub fn day_at(location: Location, day: &str) -> (BadiDate, Timestamp, Timestamp) {
    let date = BadiDate::try_from(day.parse::<Date>().unwrap()).unwrap();
    let start = date.start(location.clone()).unwrap().zoned().timestamp();
    let end = date.end(location.clone()).unwrap().zoned().timestamp();
    (date, start, end)
}

/// A move of `from` gave `moved` ("Arithmetic" in docs/design.md): on
/// `date`, between its sunsets, as far through it as `from` is through its
/// own date (rounded down to the nanosecond), at the same location.
pub fn assert_moved(
    context: &str,
    from: &BadiMoment,
    moved: Result<BadiMoment, BadiDateError>,
    date: &BadiDate,
) {
    let moved = moved.unwrap_or_else(|error| panic!("{context}: {error}"));
    let location = from.location();
    let start = date.start(location.clone()).unwrap().zoned().timestamp();
    let end = date.end(location.clone()).unwrap().zoned().timestamp();
    assert_eq!(moved.date(), *date, "{context}");
    assert!(
        start <= moved.zoned().timestamp() && moved.zoned().timestamp() < end,
        "{context}: {} outside {start} to {end}",
        moved.zoned().timestamp()
    );
    // The share as fractions of each day, in floating point, not the
    // library's whole-nanosecond arithmetic. Rounded down to the
    // nanosecond, the moment is at most one nanosecond before the exact
    // share, never after it (with a hundredth of a nanosecond for
    // floating-point rounding).
    let nanoseconds = |delta: SignedDuration| delta.as_nanos() as f64;
    let from_start = from
        .date()
        .start(location.clone())
        .unwrap()
        .zoned()
        .timestamp();
    let from_end = from
        .date()
        .end(location.clone())
        .unwrap()
        .zoned()
        .timestamp();
    let share =
        nanoseconds(from.zoned().timestamp() - from_start) / nanoseconds(from_end - from_start);
    let exact = share * nanoseconds(end - start);
    let landed = nanoseconds(moved.zoned().timestamp() - start);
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
