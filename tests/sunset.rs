//! Sunset is public, so `tools/year-table/` uses the library's own.

use badi_date::{Coordinates, get_sunset};
use chrono::{NaiveDate, TimeZone, Utc};
use chrono_tz::Asia::Tehran;

// "The rule" in docs/design.md: on 20 March 2026 the sun sets in Ṭihrán at
// 14:45:56 Universal Time.
#[test]
fn sunset_in_tehran_20_march_2026() {
    let date = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
    let sunset = get_sunset(&Some(Coordinates::TEHRAN), Tehran, date).unwrap();
    let second = Utc.with_ymd_and_hms(2026, 3, 20, 14, 45, 56).unwrap();
    let offset = sunset.with_timezone(&Utc) - second;
    assert!((0..1000).contains(&offset.num_milliseconds()), "{sunset}");
}
