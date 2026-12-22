use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeZone};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::{BadiDateError, BadiDateLike, BadiDateTime, Location, NaiveBadiDate};

/// A Badí‘ date and a clock time, with no location: like chrono's
/// `NaiveDateTime` ("Types" in `docs/design.md`).
///
/// Equal when the date and the clock time match. Not ordered: whether 7 pm
/// comes before or after noon on the same date depends on where the sun
/// sets.
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct NaiveBadiDateTime {
    date: NaiveBadiDate,
    time: NaiveTime,
}

impl NaiveBadiDateTime {
    /// The clock time `time` on `date`.
    pub fn new(date: NaiveBadiDate, time: NaiveTime) -> Self {
        Self { date, time }
    }

    /// The Badí‘ date.
    pub fn date(&self) -> NaiveBadiDate {
        self.date.clone()
    }

    /// The clock time.
    pub fn time(&self) -> NaiveTime {
        self.time
    }

    /// The moments at `location` when its clock shows this time on this
    /// date ("A clock time on a Badí‘ date, at a location" in
    /// `docs/design.md`): one, two (earliest first) or none, as from
    /// chrono's `NaiveDateTime::and_local_timezone`.
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for the date's
    /// sunsets fails.
    pub fn and_location(
        &self,
        location: Location,
    ) -> Result<MappedLocalTime<BadiDateTime>, BadiDateError> {
        let ends_on = NaiveDate::from(self.date.clone());
        let start = location.day_start(ends_on)?;
        let end = location.day_end(ends_on)?;
        let tz = location.time_zone();
        // The clock time on each day the clock shows from the start to the
        // end: usually two days, three when the sun sets after midnight
        // (Fairbanks in June), and across a day the clock skipped.
        let moments: Vec<DateTime<Tz>> = start
            .date_naive()
            .iter_days()
            .take_while(|day| *day <= end.date_naive())
            .flat_map(
                |day| match tz.from_local_datetime(&day.and_time(self.time)) {
                    MappedLocalTime::Single(a) => vec![a],
                    MappedLocalTime::Ambiguous(a, b) => vec![a, b],
                    MappedLocalTime::None => vec![],
                },
            )
            .filter(|moment| start <= *moment && *moment < end)
            .collect();
        let at = |moment: &DateTime<Tz>| {
            BadiDateTime::within(*moment, location, self.date(), start, end)
        };
        // Three or more would need the clock to show the same time three
        // times within one Badí‘ day; no time zone does. The first and last are kept.
        Ok(match moments.as_slice() {
            [] => MappedLocalTime::None,
            [only] => MappedLocalTime::Single(at(only)),
            [first, .., last] => MappedLocalTime::Ambiguous(at(first), at(last)),
        })
    }
}

/// Moves keep the clock time.
impl BadiDateLike for NaiveBadiDateTime {
    fn date(&self) -> NaiveBadiDate {
        NaiveBadiDateTime::date(self)
    }

    fn with_date(&self, date: NaiveBadiDate) -> Result<Self, BadiDateError> {
        Ok(Self::new(date, self.time))
    }
}

impl NaiveBadiDate {
    /// The clock time `time` on this date.
    pub fn and_time(&self, time: NaiveTime) -> NaiveBadiDateTime {
        NaiveBadiDateTime::new(self.clone(), time)
    }
}

#[cfg(test)]
mod tests {
    // Rules: "A clock time on a Badí‘ date, at a location", "Equality and order"
    // and "Arithmetic" in docs/design.md.

    use crate::{
        BadiDateLike, BadiDateTime, BadiMonth, Coordinates, Location, NaiveBadiDate,
        NaiveBadiDateTime,
    };
    use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeZone, Utc};
    use chrono_tz::{America::Denver, Europe::Oslo, Tz};

    fn littleton() -> Location {
        Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), Denver)
    }

    fn month(year: u16, month: u8, day: u16) -> NaiveBadiDate {
        NaiveBadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
    }

    /// The Badí‘ date that ends on a Gregorian day.
    fn ending(day: &str) -> NaiveBadiDate {
        NaiveBadiDate::try_from(day.parse::<NaiveDate>().unwrap()).unwrap()
    }

    fn time(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn denver(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Tz> {
        Denver.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
    }

    /// The moments `date` at `t` maps to in Littleton.
    fn moments(date: NaiveBadiDate, t: NaiveTime) -> MappedLocalTime<DateTime<Tz>> {
        match date.and_time(t).and_location(littleton()).unwrap() {
            MappedLocalTime::Single(a) => MappedLocalTime::Single(a.datetime()),
            MappedLocalTime::Ambiguous(a, b) => {
                MappedLocalTime::Ambiguous(a.datetime(), b.datetime())
            }
            MappedLocalTime::None => MappedLocalTime::None,
        }
    }

    // The table in "A clock time on a Badí‘ date, at a location". 1 Jamál 183
    // begins Mon 27 Apr 2026 19:50:12 and ends Tue 28 Apr 19:51:12.
    #[test]
    fn littleton_one_two_or_none() {
        assert_eq!(
            moments(month(183, 3, 1), time(19, 0)),
            MappedLocalTime::Single(denver(2026, 4, 28, 19, 0))
        );
        assert_eq!(
            moments(month(183, 3, 1), time(19, 51)),
            MappedLocalTime::Ambiguous(denver(2026, 4, 27, 19, 51), denver(2026, 4, 28, 19, 51))
        );
        // 1 Mas͟híyyat 183 begins Sat 26 Sep 18:50:20 and ends Sun 27 Sep
        // 18:48:42.
        assert_eq!(
            moments(month(183, 11, 1), time(18, 50)),
            MappedLocalTime::None
        );
    }

    // `Location::with_ymd_and_hms`, as chrono's `TimeZone::with_ymd_and_hms`:
    // the same one, two or none as a date, then a clock time, then a location.
    #[test]
    fn with_ymd_and_hms_one_two_or_none() {
        let at = |m, d, h, mi| {
            littleton()
                .with_ymd_and_hms(183, BadiMonth::try_from(m).unwrap(), d, h, mi, 0)
                .unwrap()
        };
        assert_eq!(
            at(3, 1, 19, 0),
            month(183, 3, 1)
                .and_time(time(19, 0))
                .and_location(littleton())
                .unwrap()
        );
        assert_eq!(
            at(3, 1, 19, 51),
            month(183, 3, 1)
                .and_time(time(19, 51))
                .and_location(littleton())
                .unwrap()
        );
        assert!(matches!(at(3, 1, 19, 51), MappedLocalTime::Ambiguous(..)));
        assert_eq!(at(11, 1, 18, 50), MappedLocalTime::None);
    }

    // A day not in the month is an error; a clock time that does not exist is
    // none, as in chrono.
    #[test]
    fn with_ymd_and_hms_invalid() {
        assert!(
            littleton()
                .with_ymd_and_hms(183, BadiMonth::Jamal, 20, 19, 0, 0)
                .is_err()
        );
        assert_eq!(
            littleton()
                .with_ymd_and_hms(183, BadiMonth::Jamal, 1, 24, 0, 0)
                .unwrap(),
            MappedLocalTime::None
        );
    }

    // Noon is always on the Gregorian day the date ends on; so is midnight, and
    // the evening is the day before.
    #[test]
    fn noon_midnight_and_evening() {
        assert_eq!(
            moments(month(183, 3, 1), time(12, 0)),
            MappedLocalTime::Single(denver(2026, 4, 28, 12, 0))
        );
        assert_eq!(
            moments(month(183, 3, 1), time(0, 0)),
            MappedLocalTime::Single(denver(2026, 4, 28, 0, 0))
        );
        assert_eq!(
            moments(month(183, 3, 1), time(21, 0)),
            MappedLocalTime::Single(denver(2026, 4, 27, 21, 0))
        );
    }

    // Daylight-saving changes in Denver, 2026: 02:30 on 8 March never happens;
    // 01:30 on 1 November happens twice.
    #[test]
    fn daylight_saving() {
        assert_eq!(
            moments(ending("2026-03-08"), time(2, 30)),
            MappedLocalTime::None
        );
        let early = Utc.with_ymd_and_hms(2026, 11, 1, 7, 30, 0).unwrap();
        let late = Utc.with_ymd_and_hms(2026, 11, 1, 8, 30, 0).unwrap();
        assert_eq!(
            moments(ending("2026-11-01"), time(1, 30)),
            MappedLocalTime::Ambiguous(early.with_timezone(&Denver), late.with_timezone(&Denver))
        );
    }

    // In Norway the day begins at 18:00 on the clock.
    #[test]
    fn far_north() {
        let tromso = Location::new(Coordinates::new(69.6492, 18.9553).unwrap(), Oslo);
        let date = ending("2026-06-21");
        let at = |t| {
            date.and_time(t)
                .and_location(tromso)
                .unwrap()
                .single()
                .unwrap()
                .datetime()
        };
        assert_eq!(
            at(time(19, 0)),
            Oslo.with_ymd_and_hms(2026, 6, 20, 19, 0, 0).unwrap()
        );
        assert_eq!(
            at(time(17, 0)),
            Oslo.with_ymd_and_hms(2026, 6, 21, 17, 0, 0).unwrap()
        );
        assert_eq!(
            at(time(18, 0)),
            Oslo.with_ymd_and_hms(2026, 6, 20, 18, 0, 0).unwrap()
        );
    }

    // "Conversions": a moment drops its location to give a date and clock time,
    // and comes back.
    #[test]
    fn from_a_moment_and_back() {
        let moment = denver(2026, 4, 27, 21, 0);
        let badi = BadiDateTime::at(moment, littleton()).unwrap();
        let naive = badi.naive();
        assert_eq!(naive.date(), month(183, 3, 1));
        assert_eq!(naive.time(), time(21, 0));
        assert_eq!(
            naive.and_location(littleton()).unwrap(),
            MappedLocalTime::Single(badi)
        );
    }

    // "Arithmetic": whole days, keeping the clock time.
    #[test]
    fn add_days_keeps_the_clock_time() {
        let start = month(183, 3, 1).and_time(time(19, 0));
        assert_eq!(
            start.add_days(1).unwrap(),
            month(183, 3, 2).and_time(time(19, 0))
        );
        assert_eq!(
            start.add_days(-39).unwrap(),
            month(182, 19, 19).and_time(time(19, 0))
        );
        assert!(
            month(1155, 19, 19)
                .and_time(time(19, 0))
                .add_days(1)
                .is_err()
        );
    }

    // "Equality and order": equal when the date and the clock time match.
    #[test]
    fn equality() {
        let a = NaiveBadiDateTime::new(month(183, 3, 1), time(19, 0));
        assert_eq!(a, month(183, 3, 1).and_time(time(19, 0)));
        assert_ne!(a, month(183, 3, 1).and_time(time(19, 1)));
        assert_ne!(a, month(183, 3, 2).and_time(time(19, 0)));
    }

    // "Errors": deserializing checks a value the same way as creating it.
    #[test]
    fn serde_checks_the_date() {
        let a = month(183, 3, 1).and_time(time(19, 0));
        let json = serde_json::to_string(&a).unwrap();
        assert_eq!(serde_json::from_str::<NaiveBadiDateTime>(&json).unwrap(), a);
        let bad = json.replace("\"day\":1", "\"day\":20");
        assert_ne!(bad, json);
        assert!(serde_json::from_str::<NaiveBadiDateTime>(&bad).is_err());
    }
}
