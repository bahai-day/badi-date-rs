use std::assert_matches;

use crate::test_support::{
    DateTestExt as _, TimeTestExt as _, TimeZoneTestExt as _, TimestampTestExt as _,
};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, Time},
};
// The Sun's rising and setting against the US Naval Observatory and against
// the full search.

use super::{
    DAY_SECONDS, GUESS_MARGIN, SunEvent, UNIX_EPOCH_JULIAN_DAY, delta_t_seconds, from_julian_day,
    julian_day,
};
use crate::{BadiDate, BadiDateError, Coordinates, Location, test_support::location};

mod published;

// Ṭihrán, 20 March 2026, sunset at 14:45:56 Universal Time, not rounded.
#[test]
fn tehran_sunset_20_march_2026() {
    let date = Date::ymd(2026, 3, 20);
    let sunset = Location::TEHRAN.sunset(date).unwrap().timestamp();
    let second = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 3, 20, 14, 45, 56)
        .unwrap();
    assert!(
        second <= sunset && sunset < second + SignedDuration::from_secs(1),
        "{sunset}"
    );
    assert_ne!(sunset.nanosecond(), 0, "not rounded");
}

/// `moment` is within a minute of the USNO time `h:m` UT on 2026-03-`day`.
fn near_usno(moment: Timestamp, day: u32, h: u32, m: u32) {
    let usno = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 3, day, h, m, 0)
        .unwrap();
    let gap = (moment - usno).abs();
    assert!(
        gap <= SignedDuration::from_secs(60),
        "{moment} vs USNO {usno}"
    );
}

// Where the equator meets the prime meridian, and on the 180th meridian
// from each side, at the equinox: the USNO times.
#[test]
fn null_island_and_the_date_line() {
    let evening = Date::ymd(2026, 3, 20);
    let null_island = location(0.0, 0.0, jiff::tz::TimeZone::UTC);
    near_usno(null_island.sunset(evening).unwrap().timestamp(), 20, 18, 11);
    let date = BadiDate::try_from(evening).unwrap();
    near_usno(date.sunrise(&null_island).zoned().timestamp(), 20, 6, 4);
    // On UTC+12 the sunset at 06:11 UT is 18:11 on the clock.
    for longitude in [180.0, -180.0] {
        let line = location(0.0, longitude, jiff::tz::get!("Etc/GMT-12"));
        near_usno(line.sunset(evening).unwrap().timestamp(), 20, 6, 11);
    }
}

/// Solar noon at `location`, on each 7th day of `year`, with the
/// precise sunset from the full search to the next solar noon.
fn full_search_sunsets(
    year: i32,
    location: Location,
) -> impl Iterator<Item = (Timestamp, Timestamp)> {
    let first = Date::ymd(year, 1, 1);
    let noon = Time::hms(12, 0, 0);
    (0..365).step_by(7).map(move |day| {
        let date = first + SignedDuration::from_hours(24 * (day));
        let coordinates = location.coordinates();
        let start = coordinates
            .mean_solar_noon(location.on_clock(date, noon).unwrap())
            .unwrap();
        let end = coordinates
            .mean_solar_noon(location.on_clock(date.tomorrow().unwrap(), noon).unwrap())
            .unwrap();
        let sunset = SunEvent::Sunset
            .find(coordinates, start.clone(), end)
            .unwrap()
            .unwrap();
        (start.timestamp(), sunset.timestamp())
    })
}

/// Every 10° of latitude to 60° north and south, every 45° of
/// longitude, each on the whole-hour zone of its longitude.
fn grid() -> impl Iterator<Item = Location> {
    (-6..=6).flat_map(|latitude| {
        (-4..4).map(move |step| {
            let longitude = f64::from(step * 45);
            let coordinates = Coordinates::new(f64::from(latitude * 10), longitude).unwrap();
            // Etc/GMT zones count hours west as positive.
            let tz: jiff::tz::TimeZone =
                jiff::tz::TimeZone::get(&format!("Etc/GMT{:+}", -step * 3)).unwrap();
            Location::new(coordinates, tz)
        })
    })
}

// To 60° north and south, from the table's first year to the end of the
// crate's range: the textbook sunset lands within a few minutes of the
// precise one; the search from it finds every sunset itself, within
// 0.11 s, without the full search; and the sunset found is where the Sun's
// centre crosses the horizon: above it 20 ms before, below it 20 ms after.
#[test]
fn sunsets_on_the_grid() {
    let margin = 0.02 / DAY_SECONDS;
    for year in [2015, 2064, 2800] {
        for location in grid() {
            let coordinates = location.coordinates();
            for (start, precise) in full_search_sunsets(year, location.clone()) {
                let from = julian_day(start);
                let precise = julian_day(precise);
                let guess = coordinates.estimated_sunset(from - GUESS_MARGIN).unwrap();
                let minutes = (guess - precise).abs() * 1440.0;
                assert!(minutes < 4.0, "{location:?} {start}: {minutes} min");
                let delta_t = delta_t_seconds(from).unwrap();
                let found = coordinates
                    .sunset_near(guess, delta_t)
                    .unwrap_or_else(|| panic!("{location:?} {start}: none"));
                let gap = (found - precise).abs() * DAY_SECONDS;
                assert!(gap <= 0.11, "{location:?} {start}: {gap} s");
                // The search itself, so a point inside a clock region
                // (60° N, 135° W is in Canada's) is still checked.
                let end = start + SignedDuration::from_hours(24);
                let sunset = coordinates
                    .sunset_between(
                        start.to_zoned_datetime(jiff::tz::TimeZone::UTC),
                        end.to_zoned_datetime(jiff::tz::TimeZone::UTC),
                    )
                    .unwrap()
                    .unwrap();
                let sunset = julian_day(sunset.timestamp());
                let before = coordinates.sun_above_horizon(sunset - margin, delta_t);
                let after = coordinates.sun_above_horizon(sunset + margin, delta_t);
                // Seconds off: the height over its rate of change.
                let off = 0.02 * (before + after) / (before - after);
                assert!(before > 0.0 && after < 0.0, "{location:?} {start}: {off} s");
            }
        }
    }
}

// From a guess far from the sunset the search gives up: at sunrise the
// Sun is rising, not setting; from solar noon or the early afternoon the
// first straight line points far outside the 20 minutes allowed. A range that ends before the
// evening's sunset has none.
#[test]
fn the_search_from_a_wrong_guess_gives_up() {
    let tehran = Coordinates::TEHRAN;
    let sunrise = julian_day(
        jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 3, 20, 2, 38, 0)
            .unwrap(),
    );
    let delta_t = delta_t_seconds(sunrise).unwrap();
    assert_eq!(tehran.sunset_near(sunrise, delta_t), None);
    let noon = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 3, 20, 8, 35, 0)
        .unwrap();
    assert_eq!(tehran.sunset_near(julian_day(noon), delta_t), None);
    // Two hours after noon the Sun is setting, but slowly: the first line
    // crosses the horizon hours away.
    let afternoon = julian_day(noon + SignedDuration::from_hours(2));
    assert_eq!(tehran.sunset_near(afternoon, delta_t), None);
    let early = noon + SignedDuration::from_hours(1);
    assert_eq!(
        tehran
            .sunset_between(
                noon.to_zoned_datetime(jiff::tz::TimeZone::UTC),
                early.to_zoned_datetime(jiff::tz::TimeZone::UTC),
            )
            .unwrap(),
        None
    );
}

// Near 65.73° N at the June solstice (90° − 23.44° − 0.83°), the midnight Sun
// only grazes the horizon: its height hardly changes, so the straight lines
// close in too slowly. Metre by metre across that latitude, the search gives
// up or finds a true crossing, never a moment when the Sun is elsewhere.
#[test]
fn the_search_where_the_sun_grazes_the_horizon() {
    let midnight = julian_day(
        jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 6, 22, 0, 2, 0)
            .unwrap(),
    );
    let delta_t = delta_t_seconds(midnight).unwrap();
    let (mut found, mut gave_up) = (0, 0);
    for step in 0..2_000 {
        let latitude = 65.72 + f64::from(step) * 0.000_01;
        let place = Coordinates::new(latitude, 0.0).unwrap();
        for minutes in [5.0, 10.0, 15.0] {
            let Some(sunset) = place.sunset_near(midnight - minutes / 1440.0, delta_t) else {
                gave_up += 1;
                continue;
            };
            let height = place.sun_above_horizon(sunset, delta_t);
            assert!(height.abs() < 1e-5, "{latitude}: {height}°");
            found += 1;
        }
    }
    assert!(found > 0 && gave_up > 0, "{found} found, {gave_up} not");
}

// Where the sun does not set, there is no guess.
#[test]
fn no_estimate_without_a_sunset() {
    let north_pole = Coordinates::new(89.0, 0.0).unwrap();
    let june = julian_day(
        jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 6, 21, 12, 0, 0)
            .unwrap(),
    );
    assert_eq!(north_pole.estimated_sunset(june), None);
}

// A reversed search interval, which no internal caller passes, is an error
// from the search, not a panic: the same search also fails inside
// `solar-positioning` for reasons this crate cannot rule out.
#[test]
fn a_reversed_internal_search_interval_is_an_error() {
    let noon = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 3, 20, 12, 0, 0)
        .unwrap();
    let later = noon + SignedDuration::from_hours(24);
    let reversed = Coordinates::TEHRAN.sunset_between(
        later.to_zoned_datetime(jiff::tz::TimeZone::UTC),
        noon.to_zoned_datetime(jiff::tz::TimeZone::UTC),
    );
    assert_matches!(&reversed, Err(BadiDateError::CalculationFailed(message)) if !message.is_empty(),
        "{reversed:?}");
}

// A Julian day that is no number is a failed calculation; one past the
// moments Jiff holds, which public dates can reach, is not supported.
#[test]
fn bad_astronomy_inputs_are_errors() {
    for day in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_matches!(
            from_julian_day(day),
            Err(BadiDateError::CalculationFailed(_)),
            "{day}"
        );
    }
    for day in [1e100, -1e100] {
        assert_matches!(
            from_julian_day(day),
            Err(BadiDateError::DateNotSupported),
            "{day}"
        );
    }
    assert_eq!(
        from_julian_day(UNIX_EPOCH_JULIAN_DAY).unwrap(),
        jiff::tz::TimeZone::UTC
            .at_ymd_hms(1970, 1, 1, 0, 0, 0)
            .unwrap()
    );
}

// A failure in the astronomy is an error, never a silent 18:00.
#[test]
fn sunset_outside_the_astronomy_range_is_err() {
    let date = Date::ymd(7000, 3, 20);
    assert_matches!(
        Location::TEHRAN.real_sunset(date),
        Err(BadiDateError::DateNotSupported)
    );
}
