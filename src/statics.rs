use chrono::NaiveTime;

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

/// Sunrise (local time) where the day begins at a clock time.
pub(crate) const SUNRISE_FALLBACK: NaiveTime = match NaiveTime::from_hms_opt(6, 0, 0) {
    Some(time) => time,
    None => NaiveTime::MIN,
};

/// Beyond this latitude, north or south, and outside the clock regions,
/// the day begins at 18:00 ("Clock times in the far north and south" in
/// `docs/design.md`).
pub(crate) const CLOCK_LATITUDE: f64 = 60.0;

/// Noon: each evening's sunset is searched for from noon to noon.
pub(crate) const NOON: NaiveTime = match NaiveTime::from_hms_opt(12, 0, 0) {
    Some(time) => time,
    None => NaiveTime::MIN,
};
