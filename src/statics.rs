use std::sync::LazyLock;

use chrono::{DateTime, NaiveTime, TimeZone};
use chrono_tz::{Asia::Tehran, Tz};

pub(crate) const YEAR_ONE_IN_GREGORIAN: i32 = 1844;
pub(crate) const YEAR_ZERO_IN_GREGORIAN: i32 = YEAR_ONE_IN_GREGORIAN - 1;

/// The last year in the World Centre table ("Supported range" in `docs/design.md`).
pub(crate) const LAST_YEAR_CONFIRMED: u16 = 221;

/// The last whole year the astronomy reaches ("Supported range" in `docs/design.md`).
pub(crate) const LAST_YEAR_SUPPORTED: u16 = 1155;

pub(crate) const AYYAMIHA_DAY_1: u16 = 343;
pub(crate) const AYYAMIHA_DAY_0: u16 = AYYAMIHA_DAY_1 - 1;

/// Start of the day (local time) when there is no sunset to use.
pub(crate) const START_OF_DAY_FALLBACK: NaiveTime = match NaiveTime::from_hms_opt(18, 0, 0) {
    Some(time) => time,
    None => NaiveTime::MIN,
};

/// Noon: each evening's sunset is searched for from noon to noon.
pub(crate) const NOON: NaiveTime = match NaiveTime::from_hms_opt(12, 0, 0) {
    Some(time) => time,
    None => NaiveTime::MIN,
};

/// First supported moment: midnight starting 21 March 1844 in Tehran.
pub(crate) static FIRST_GREGORIAN_DATE_SUPPORTED: LazyLock<Option<DateTime<Tz>>> =
    LazyLock::new(|| {
        Tehran
            .with_ymd_and_hms(YEAR_ONE_IN_GREGORIAN, 3, 21, 0, 0, 0)
            .earliest()
    });
