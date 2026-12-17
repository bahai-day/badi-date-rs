//! Sunset in Ṭihrán, computed as the library computes it (`get_sunset` in
//! `src/badi_date/util.rs`; "When a day begins" in `docs/design.md`).

use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::{Asia::Tehran, Tz};
use solar_positioning::{Horizon, Location, SolarEvents};

use crate::{
    Result,
    astronomy::{delta_t_days, from_julian_day, julian_day},
};

/// `Coordinates::TEHRAN` in the library.
const TEHRAN: Location = Location {
    latitude: 35.6892,
    longitude: 51.3890,
};

/// The moment `time` on `date` in `tz`; if a daylight-saving change skips
/// it, the first valid time after it (`local_datetime` in the library).
fn local_datetime(tz: Tz, date: NaiveDate, time: NaiveTime) -> DateTime<Tz> {
    let naive = date.and_time(time);
    (0..=96_i64)
        .find_map(|quarter_hours| {
            let shifted = naive.checked_add_signed(TimeDelta::try_minutes(15 * quarter_hours)?)?;
            tz.from_local_datetime(&shifted).earliest()
        })
        .unwrap_or_else(|| tz.from_utc_datetime(&naive))
}

/// The sunset in Ṭihrán on its local `date`: the Sun's centre 50′ below a
/// sea-level horizon, from `solar-positioning`.
pub(crate) fn tehran_sunset(date: NaiveDate) -> Result<DateTime<Utc>> {
    let next_date = date.succ_opt().ok_or(format!("no day after {date}"))?;
    let start = julian_day(&local_datetime(Tehran, date, NaiveTime::MIN));
    let end = julian_day(&local_datetime(Tehran, next_date, NaiveTime::MIN));
    let delta_t = delta_t_days(start)? * 86_400.0;
    let sunset = SolarEvents::new()
        .next_set_from_julian(start, end, TEHRAN, delta_t, Horizon::SunriseSunset)
        .map_err(|error| error.to_string())?
        .ok_or(format!("no sunset in Ṭihrán on {date}"))?;
    from_julian_day(sunset)
}
