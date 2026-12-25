use jiff::{ZonedDateTime, civil::Time};
use serde::{Deserialize, Serialize};

use crate::{BadiDate, BadiDateError, BadiDateLike, BadiMoment, LocalMoments, Location};

/// A Badí‘ date and a clock time, with no location: like Jiff's
/// `civil::DateTime` ("Types" in `docs/design.md`).
///
/// Equal when the date and the clock time match. Not ordered: whether 7 pm
/// comes before or after noon on the same date depends on where the sun
/// sets.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct BadiDateTime {
    date: BadiDate,
    time: Time,
}

impl BadiDateTime {
    /// The clock time `time` on `date`.
    pub fn new(date: BadiDate, time: Time) -> Self {
        Self { date, time }
    }

    /// The Badí‘ date.
    pub fn date(&self) -> BadiDate {
        self.date
    }

    /// The clock time.
    pub fn time(&self) -> Time {
        self.time
    }

    /// The moments at `location` when its clock shows this time on this
    /// date ("A clock time on a Badí‘ date, at a location" in
    /// `docs/design.md`): one, two (earliest first) or none.
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for the date's
    /// sunsets fails.
    pub fn and_location(
        &self,
        location: Location,
    ) -> Result<LocalMoments<BadiMoment>, BadiDateError> {
        let (start, end) = self.date.sunsets(location.clone())?;
        // The clock time on each day the clock did not skip, from the start to the
        // end: usually two days, three when the sun sets after midnight
        // (Fairbanks in June), and across a day the clock skipped.
        let mut moments = Vec::new();
        let mut day = start.date();
        loop {
            let on_day = location.resolve(day, self.time)?;
            match on_day {
                LocalMoments::None => {}
                LocalMoments::One(moment) => moments.push(moment),
                LocalMoments::Two { earlier, later } => {
                    moments.push(earlier);
                    moments.push(later);
                }
            }
            if day == end.date() {
                break;
            }
            day = day
                .tomorrow()
                .map_err(|_| BadiDateError::DateNotSupported)?;
        }
        moments.retain(|moment| {
            start.timestamp() <= moment.timestamp() && moment.timestamp() < end.timestamp()
        });
        let at = |moment: ZonedDateTime| {
            BadiMoment::within(
                moment,
                location.clone(),
                self.date,
                start.clone(),
                end.clone(),
            )
        };
        // Three or more would need the clock to show the same time three
        // times within one Badí‘ day; no time zone does. The first and last are kept.
        Ok(match moments.as_slice() {
            [] => LocalMoments::None,
            [only] => LocalMoments::One(at(only.clone())),
            [first, .., last] => LocalMoments::Two {
                earlier: at(first.clone()),
                later: at(last.clone()),
            },
        })
    }
}

/// Moves keep the clock time.
impl BadiDateLike for BadiDateTime {
    fn date(&self) -> BadiDate {
        BadiDateTime::date(self)
    }

    fn with_date(&self, date: BadiDate) -> Result<Self, BadiDateError> {
        Ok(Self::new(date, self.time))
    }
}

impl BadiDate {
    /// The clock time `time` on this date.
    pub fn and_time(&self, time: Time) -> BadiDateTime {
        BadiDateTime::new(*self, time)
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::{TimeTestExt as _, TimeZoneTestExt as _, ZonedTestExt as _};
    use jiff::{
        Timestamp,
        civil::{Date, Time},
    };
    // Rules: "A clock time on a Badí‘ date, at a location", "Equality and order"
    // and "Arithmetic" in docs/design.md.

    use crate::{
        BadiDate, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth, Coordinates, Location,
    };

    fn littleton() -> Location {
        Location::new(
            Coordinates::new(39.613319, -105.016647).unwrap(),
            jiff::tz::get!("America/Denver"),
        )
    }

    fn month(year: u16, month: u8, day: u16) -> BadiDate {
        BadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
    }

    /// The Badí‘ date that ends on a Gregorian day.
    fn ending(day: &str) -> BadiDate {
        BadiDate::try_from(day.parse::<Date>().unwrap()).unwrap()
    }

    fn time(h: u32, m: u32) -> Time {
        Time::from_hms_opt(h, m, 0).unwrap()
    }

    fn denver(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> Timestamp {
        jiff::tz::get!("America/Denver")
            .at_ymd_hms(y, mo, d, h, mi, 0)
            .unwrap()
    }

    /// The moments `date` at `t` maps to in Littleton.
    fn moments(date: BadiDate, t: Time) -> crate::LocalMoments<Timestamp> {
        match date.and_time(t).and_location(littleton()).unwrap() {
            crate::LocalMoments::One(a) => crate::LocalMoments::One(a.zoned().timestamp()),
            crate::LocalMoments::Two { earlier, later } => crate::LocalMoments::Two {
                earlier: earlier.zoned().timestamp(),
                later: later.zoned().timestamp(),
            },
            crate::LocalMoments::None => crate::LocalMoments::None,
        }
    }

    // The table in "A clock time on a Badí‘ date, at a location". 1 Jamál 183
    // begins Mon 27 Apr 2026 19:50:12 and ends Tue 28 Apr 19:51:12.
    #[test]
    fn littleton_one_two_or_none() {
        assert_eq!(
            moments(month(183, 3, 1), time(19, 0)),
            crate::LocalMoments::One(denver(2026, 4, 28, 19, 0))
        );
        assert_eq!(
            moments(month(183, 3, 1), time(19, 51)),
            crate::LocalMoments::Two {
                earlier: denver(2026, 4, 27, 19, 51),
                later: denver(2026, 4, 28, 19, 51),
            }
        );
        // 1 Mas͟híyyat 183 begins Sat 26 Sep 18:50:20 and ends Sun 27 Sep
        // 18:48:42.
        assert_eq!(
            moments(month(183, 11, 1), time(18, 50)),
            crate::LocalMoments::None
        );
    }

    // `Location::at` gives the same one, two or none as a date, then a clock
    // time, then a location.
    #[test]
    fn at_one_two_or_none() {
        let at = |m, d, h, mi| {
            littleton()
                .at(183, BadiMonth::try_from(m).unwrap(), d, h, mi, 0)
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
        assert!(matches!(at(3, 1, 19, 51), crate::LocalMoments::Two { .. }));
        assert_eq!(at(11, 1, 18, 50), crate::LocalMoments::None);
    }

    // A day not in the month is an error; a clock time that does not exist is
    // none.
    #[test]
    fn at_invalid() {
        assert!(littleton().at(183, BadiMonth::Jamal, 20, 19, 0, 0).is_err());
        assert_eq!(
            littleton().at(183, BadiMonth::Jamal, 1, 24, 0, 0).unwrap(),
            crate::LocalMoments::None
        );
    }

    // Noon is always on the Gregorian day the date ends on; so is midnight, and
    // the evening is the day before.
    #[test]
    fn noon_midnight_and_evening() {
        assert_eq!(
            moments(month(183, 3, 1), time(12, 0)),
            crate::LocalMoments::One(denver(2026, 4, 28, 12, 0))
        );
        assert_eq!(
            moments(month(183, 3, 1), time(0, 0)),
            crate::LocalMoments::One(denver(2026, 4, 28, 0, 0))
        );
        assert_eq!(
            moments(month(183, 3, 1), time(21, 0)),
            crate::LocalMoments::One(denver(2026, 4, 27, 21, 0))
        );
    }

    // Daylight-saving changes in America/Denver, 2026: 02:30 on 8 March never happens;
    // 01:30 on 1 November happens twice.
    #[test]
    fn daylight_saving() {
        assert_eq!(
            moments(ending("2026-03-08"), time(2, 30)),
            crate::LocalMoments::None
        );
        let early = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 11, 1, 7, 30, 0)
            .unwrap();
        let late = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 11, 1, 8, 30, 0)
            .unwrap();
        assert_eq!(
            moments(ending("2026-11-01"), time(1, 30)),
            crate::LocalMoments::Two {
                earlier: early.with_timezone(&jiff::tz::get!("America/Denver")),
                later: late.with_timezone(&jiff::tz::get!("America/Denver")),
            }
        );
    }

    // In Norway the day begins at 18:00 on the clock.
    #[test]
    fn far_north() {
        let tromso = Location::new(
            Coordinates::new(69.6492, 18.9553).unwrap(),
            jiff::tz::get!("Europe/Oslo"),
        );
        let date = ending("2026-06-21");
        let at = |t| {
            date.and_time(t)
                .and_location(tromso.clone())
                .unwrap()
                .one()
                .unwrap()
                .zoned()
                .timestamp()
        };
        assert_eq!(
            at(time(19, 0)),
            jiff::tz::get!("Europe/Oslo")
                .at_ymd_hms(2026, 6, 20, 19, 0, 0)
                .unwrap()
        );
        assert_eq!(
            at(time(17, 0)),
            jiff::tz::get!("Europe/Oslo")
                .at_ymd_hms(2026, 6, 21, 17, 0, 0)
                .unwrap()
        );
        assert_eq!(
            at(time(18, 0)),
            jiff::tz::get!("Europe/Oslo")
                .at_ymd_hms(2026, 6, 20, 18, 0, 0)
                .unwrap()
        );
    }

    // "Conversions": a moment drops its location to give a date and clock time,
    // and comes back.
    #[test]
    fn from_a_moment_and_back() {
        let moment = denver(2026, 4, 27, 21, 0);
        let badi = BadiMoment::at(moment, littleton()).unwrap();
        let naive = badi.local();
        assert_eq!(naive.date(), month(183, 3, 1));
        assert_eq!(naive.time(), time(21, 0));
        assert_eq!(
            naive.and_location(littleton()).unwrap(),
            crate::LocalMoments::One(badi)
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
        let a = BadiDateTime::new(month(183, 3, 1), time(19, 0));
        assert_eq!(a, month(183, 3, 1).and_time(time(19, 0)));
        assert_ne!(a, month(183, 3, 1).and_time(time(19, 1)));
        assert_ne!(a, month(183, 3, 2).and_time(time(19, 0)));
    }

    // "Errors": deserializing checks a value the same way as creating it.
    #[test]
    fn serde_checks_the_date() {
        let a = month(183, 3, 1).and_time(time(19, 0));
        let json = serde_json::to_string(&a).unwrap();
        assert_eq!(serde_json::from_str::<BadiDateTime>(&json).unwrap(), a);
        let bad = json.replace("\"day\":1", "\"day\":20");
        assert_ne!(bad, json);
        assert!(serde_json::from_str::<BadiDateTime>(&bad).is_err());
    }
}
