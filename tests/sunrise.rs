// The sunrise during a Badí‘ day, as badiDate gives it: the real sunrise,
// the Sun's centre 50′ below a sea-level horizon ("When a day begins" in
// docs/design.md); where the day begins at a clock time, 06:00 on the clock
// ("Clock times in the far north and south"). Real sunrises are from the US
// Naval Observatory, rounded to the minute:
// https://aa.usno.navy.mil/api/rstt/oneday

use badi_date::{BadiDateLike, BadiDateTime, BadiMonth, Coordinates, Location, NaiveBadiDate};
use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Utc};
use chrono_tz::{America, Atlantic, Europe, Tz};

fn location(latitude: f64, longitude: f64, tz: Tz) -> Location {
    Location::new(Coordinates::new(latitude, longitude).unwrap(), tz)
}

/// The Badí‘ date that ends in the evening of `y-m-d`.
fn ending(y: i32, m: u32, d: u32) -> NaiveBadiDate {
    NaiveBadiDate::try_from(NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap()
}

/// The sunrise during the Badí‘ date that ends in the evening of `y-m-d`.
fn sunrise(location: Location, y: i32, m: u32, d: u32) -> DateTime<Tz> {
    ending(y, m, d).sunrise(location).unwrap().datetime()
}

/// `hour`:`minute` on the clock at `location` on `y-m-d`.
fn clock(location: Location, y: i32, m: u32, d: u32, hour: u32, minute: u32) -> DateTime<Tz> {
    location
        .time_zone()
        .with_ymd_and_hms(y, m, d, hour, minute, 0)
        .unwrap()
}

/// `moment` is within a minute of the rounded USNO time `minute`.
fn near<T: TimeZone>(moment: DateTime<Tz>, minute: DateTime<T>) {
    let off = (moment - minute.with_timezone(&moment.timezone())).abs();
    assert!(
        off <= TimeDelta::minutes(1),
        "{moment}, expected {minute:?}"
    );
}

// Ṭihrán: the morning of 20 March 2026, 02:38 UT.
#[test]
fn real_sunrise_in_tehran() {
    near(
        sunrise(Location::TEHRAN, 2026, 3, 20),
        Utc.with_ymd_and_hms(2026, 3, 20, 2, 38, 0).unwrap(),
    );
}

// Real sunrises around the world in June, December and the Fast, in UT.
// Sydney's mornings are the evening before in UT.
#[test]
fn real_sunrises_around_the_world() {
    use chrono_tz::{Africa, Asia, Australia};
    let haifa = location(32.8184, 34.9885, Asia::Jerusalem);
    let littleton = location(39.613319, -105.016647, America::Denver);
    let sydney = location(-33.8688, 151.2093, Australia::Sydney);
    let nairobi = location(-1.2921, 36.8219, Africa::Nairobi);
    let stockholm = location(59.3293, 18.0686, Europe::Stockholm);
    let edmonton = location(53.5461, -113.4938, America::Edmonton);
    let utc = |y, m, d, h, mi| Utc.with_ymd_and_hms(y, m, d, h, mi, 0).unwrap();
    let cases = [
        (haifa, (2026, 6, 21), utc(2026, 6, 21, 2, 32)),
        (haifa, (2026, 12, 21), utc(2026, 12, 21, 4, 38)),
        (haifa, (2027, 3, 10), utc(2027, 3, 10, 3, 57)),
        (littleton, (2026, 6, 21), utc(2026, 6, 21, 11, 33)),
        (littleton, (2026, 12, 21), utc(2026, 12, 21, 14, 17)),
        (littleton, (2027, 3, 10), utc(2027, 3, 10, 13, 19)),
        (sydney, (2026, 6, 22), utc(2026, 6, 21, 21, 0)),
        (sydney, (2026, 12, 21), utc(2026, 12, 20, 18, 41)),
        (sydney, (2027, 3, 11), utc(2027, 3, 10, 19, 51)),
        (nairobi, (2026, 6, 21), utc(2026, 6, 21, 3, 33)),
        (nairobi, (2026, 12, 21), utc(2026, 12, 21, 3, 25)),
        (nairobi, (2027, 3, 10), utc(2027, 3, 10, 3, 39)),
        (stockholm, (2026, 6, 21), utc(2026, 6, 21, 1, 31)),
        (stockholm, (2026, 12, 21), utc(2026, 12, 21, 7, 43)),
        (stockholm, (2027, 3, 10), utc(2027, 3, 10, 5, 20)),
        (edmonton, (2026, 6, 21), utc(2026, 6, 21, 11, 4)),
        (edmonton, (2026, 12, 21), utc(2026, 12, 21, 15, 48)),
        (edmonton, (2027, 3, 10), utc(2027, 3, 10, 14, 1)),
    ];
    for (location, (y, m, d), usno) in cases {
        near(sunrise(location, y, m, d), usno);
    }
}

// On a `BadiDateTime`, the sunrise of its date at its location, on the same
// date; the next date's sunrise comes from its end.
#[test]
fn sunrise_of_a_badi_date_time() {
    let noon = Utc.with_ymd_and_hms(2026, 3, 20, 12, 0, 0).unwrap();
    let moment = BadiDateTime::at(noon, Location::TEHRAN).unwrap();
    let today = moment.sunrise().unwrap();
    near(
        today.datetime(),
        Utc.with_ymd_and_hms(2026, 3, 20, 2, 38, 0).unwrap(),
    );
    assert_eq!(today.date(), moment.date());
    assert_eq!(today.location(), moment.location());
    near(
        moment.end().unwrap().sunrise().unwrap().datetime(),
        Utc.with_ymd_and_hms(2026, 3, 21, 2, 37, 0).unwrap(),
    );
}

// Iceland, Norway, Sweden's Norrland: 06:00 on the clock.
#[test]
fn six_on_the_clock() {
    let reykjavik = location(64.1466, -21.9426, Atlantic::Reykjavik);
    let tromso = location(69.6492, 18.9553, Europe::Oslo);
    let umea = location(63.8258, 20.2630, Europe::Stockholm);
    for location in [reykjavik, tromso, umea] {
        assert_eq!(
            sunrise(location, 2026, 6, 21),
            clock(location, 2026, 6, 21, 6, 0)
        );
        assert_eq!(
            sunrise(location, 2026, 12, 21),
            clock(location, 2026, 12, 21, 6, 0)
        );
    }
}

// Canada north of 60°: 06:30 on the clock.
#[test]
fn canada() {
    let whitehorse = location(60.7212, -135.0568, America::Whitehorse);
    assert_eq!(
        sunrise(whitehorse, 2026, 6, 21),
        clock(whitehorse, 2026, 6, 21, 6, 30)
    );
}

// Alaska has no ruling found: beyond 60° 06:00 on the clock, summer and
// winter.
#[test]
fn alaska() {
    let fairbanks = location(64.8378, -147.7164, America::Anchorage);
    assert_eq!(
        sunrise(fairbanks, 2026, 6, 21),
        clock(fairbanks, 2026, 6, 21, 6, 0)
    );
    assert_eq!(
        sunrise(fairbanks, 2026, 12, 21),
        clock(fairbanks, 2026, 12, 21, 6, 0)
    );
}

// Finland: 06:00 standard time, so 07:00 in summer, and the real sunrise
// during ‘Alá, 2–20 March 2027 (World Centre table).
#[test]
fn finland() {
    let helsinki = location(60.1699, 24.9384, Europe::Helsinki);
    assert_eq!(
        sunrise(helsinki, 2026, 6, 21),
        clock(helsinki, 2026, 6, 21, 7, 0)
    );
    assert_eq!(
        sunrise(helsinki, 2026, 12, 21),
        clock(helsinki, 2026, 12, 21, 6, 0)
    );
    assert_eq!(ending(2027, 3, 10).month(), BadiMonth::Ala);
    near(
        sunrise(helsinki, 2027, 3, 10),
        clock(helsinki, 2027, 3, 10, 6, 53),
    );
}

// Elsewhere beyond 60°: 06:00 on the clock, also in the polar night.
#[test]
fn elsewhere_beyond_60_degrees() {
    let murmansk = location(68.9585, 33.0827, Europe::Moscow);
    assert_eq!(
        sunrise(murmansk, 2026, 12, 21),
        clock(murmansk, 2026, 12, 21, 6, 0)
    );
    let antarctic_coast = location(-67.0, 14.0, Tz::UTC);
    assert_eq!(
        sunrise(antarctic_coast, 2026, 3, 20),
        clock(antarctic_coast, 2026, 3, 20, 6, 0)
    );
}
