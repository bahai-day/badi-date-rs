use jiff::{ZonedDateTime, civil::Time};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{BadiDate, BadiDateError, BadiDateLike, BadiMoment, LocalMoments, Location};

/// A Badí‘ date paired with a wall-clock time, without a location.
///
/// This is the Badí‘ counterpart to [`jiff::civil::DateTime`]. Use it for a
/// scheduled local clock time on a date, such as "19:00 on 1 Bahá", before
/// resolving it at a specific [`Location`].
///
/// Two values are equal when both their date and clock time match. This type
/// does not implement `Ord` because whether 19:00 comes before or after 12:00
/// on the same Badí‘ date depends on when sunset occurs at a given location.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct BadiDateTime {
    date: BadiDate,
    #[serde(deserialize_with = "deserialize_time")]
    time: Time,
}

/// A clock time from its text, second 60 refused ([`reject_second_60`]).
fn deserialize_time<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Time, D::Error> {
    let text = String::deserialize(deserializer)?;
    reject_second_60(&text).map_err(serde::de::Error::custom)?;
    text.parse().map_err(serde::de::Error::custom)
}

/// [`BadiDateError::LeapSecondNotSupported`] for ISO 8601 text, a clock
/// time alone or after its date, at second 60: Jiff would read it as 59.
pub(crate) fn reject_second_60(text: &str) -> Result<(), BadiDateError> {
    let clock = text
        .split_once(['T', 't', ' '])
        .map_or(text, |(_, clock)| clock);
    let second = clock.bytes().filter(|&byte| byte != b':').skip(4).take(2);
    if second.eq(*b"60") {
        Err(BadiDateError::LeapSecondNotSupported)
    } else {
        Ok(())
    }
}

impl BadiDateTime {
    /// Creates a `BadiDateTime` from a Badí‘ date and a wall-clock time.
    pub fn new(date: BadiDate, time: Time) -> Self {
        Self { date, time }
    }

    /// Returns the Badí‘ date.
    pub fn date(&self) -> BadiDate {
        self.date
    }

    /// Returns the wall-clock time.
    pub fn time(&self) -> Time {
        self.time
    }

    /// Resolves this date and wall-clock time at `location`.
    ///
    /// Because sunset shifts slightly each day (and clocks shift for daylight
    /// saving time), a wall-clock time on a Badí‘ date can occur once, twice
    /// (returned in chronological order), or not at all. See [`LocalMoments`].
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::CalculationFailed`] if the sunset calculation
    /// fails.
    pub fn and_location(
        &self,
        location: &Location,
    ) -> Result<LocalMoments<BadiMoment>, BadiDateError> {
        let (start, end) = self.date.sunsets(location)?;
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
            day = day.tomorrow().map_err(BadiDateError::from_jiff_range)?;
        }
        moments.retain(|moment| {
            start.timestamp() <= moment.timestamp() && moment.timestamp() < end.timestamp()
        });
        let at = |moment: ZonedDateTime| {
            BadiMoment::within(moment, location, self.date, start.clone(), end.clone())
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
    /// Combines this date with a wall-clock time to create a [`BadiDateTime`].
    pub fn and_time(&self, time: Time) -> BadiDateTime {
        BadiDateTime::new(*self, time)
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::{TimeTestExt as _, TimeZoneTestExt as _, cities, location, world};
    use jiff::{
        SignedDuration, Timestamp,
        civil::{Date, Time},
    };
    // Rules: "A clock time on a Badí‘ date, at a location", "Equality and order"
    // and "Arithmetic" in docs/design.md.

    use crate::{
        BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth, Coordinates,
        Location,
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
        match date.and_time(t).and_location(&littleton()).unwrap() {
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
                .at(183, BadiMonth::try_from(m).unwrap(), d, time(h, mi))
                .unwrap()
        };
        assert_eq!(
            at(3, 1, 19, 0),
            month(183, 3, 1)
                .and_time(time(19, 0))
                .and_location(&littleton())
                .unwrap()
        );
        assert_eq!(
            at(3, 1, 19, 51),
            month(183, 3, 1)
                .and_time(time(19, 51))
                .and_location(&littleton())
                .unwrap()
        );
        assert!(matches!(at(3, 1, 19, 51), crate::LocalMoments::Two { .. }));
        assert_eq!(at(11, 1, 18, 50), crate::LocalMoments::None);
    }

    // A day not in the month is an error.
    #[test]
    fn at_invalid() {
        assert!(matches!(
            littleton().at(183, BadiMonth::Jamal, 20, time(19, 0)),
            Err(BadiDateError::DayInvalid { day: 20, .. })
        ));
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

    // Daylight-saving changes in 2026: a clock time the change skips never
    // happens, and one it repeats happens twice. Lord Howe Island's clock
    // moves by only 30 minutes.
    #[test]
    fn daylight_saving() {
        let sydney = location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney"));
        let lord_howe = location(-31.5553, 159.0821, jiff::tz::get!("Australia/Lord_Howe"));
        let berlin = location(52.52, 13.405, jiff::tz::get!("Europe/Berlin"));
        // The place, the skipped time, the repeated time and its two moments.
        let cases = [
            (
                littleton(),
                ("2026-03-08", time(2, 30)),
                ("2026-11-01", time(1, 30)),
                ["2026-11-01T07:30:00Z", "2026-11-01T08:30:00Z"],
            ),
            (
                berlin,
                ("2026-03-29", time(2, 30)),
                ("2026-10-25", time(2, 30)),
                ["2026-10-25T00:30:00Z", "2026-10-25T01:30:00Z"],
            ),
            (
                sydney,
                ("2026-10-04", time(2, 30)),
                ("2026-04-05", time(2, 30)),
                ["2026-04-04T15:30:00Z", "2026-04-04T16:30:00Z"],
            ),
            (
                lord_howe,
                ("2026-10-04", time(2, 15)),
                ("2026-04-05", time(1, 45)),
                ["2026-04-04T14:45:00Z", "2026-04-04T15:15:00Z"],
            ),
        ];
        for (place, (skipped_on, skipped), (repeated_on, repeated), [early, late]) in cases {
            let at = |day, clock| {
                ending(day)
                    .and_time(clock)
                    .and_location(&place)
                    .unwrap()
                    .map(|moment| moment.zoned().timestamp())
            };
            assert_eq!(
                at(skipped_on, skipped),
                crate::LocalMoments::None,
                "{place:?}"
            );
            assert_eq!(
                at(repeated_on, repeated),
                crate::LocalMoments::Two {
                    earlier: early.parse().unwrap(),
                    later: late.parse().unwrap(),
                },
                "{place:?}"
            );
        }
    }

    // "A clock time on a Badí‘ date, at a location", everywhere: when the
    // sun sets later than the evening before, the clock times between the
    // two sunsets happen twice on the date; when it sets earlier, never.
    #[test]
    fn between_the_two_sunsets_twice_or_never() {
        for (city, place) in cities() {
            for day in ["2026-04-28", "2026-09-27"] {
                let date = ending(day);
                let start = date.start(&place).unwrap().time();
                let end = date.end(&place).unwrap().time();
                let halfway = start + start.duration_until(end) / 2;
                let found = date.and_time(halfway).and_location(&place).unwrap();
                let expected = if start < end { 2 } else { 0 };
                let count = match found {
                    crate::LocalMoments::None => 0,
                    crate::LocalMoments::One(_) => 1,
                    crate::LocalMoments::Two { .. } => 2,
                };
                assert_eq!(count, expected, "{city} {day}: {start} to {end}");
            }
        }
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
                .and_location(&tromso)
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
        let badi = BadiMoment::at(moment, &littleton()).unwrap();
        let naive = badi.local();
        assert_eq!(naive.date(), month(183, 3, 1));
        assert_eq!(naive.time(), time(21, 0));
        assert_eq!(
            naive.and_location(&littleton()).unwrap(),
            crate::LocalMoments::One(badi)
        );
        // Everywhere, every three hours through a day: the moment is the
        // one, or one of the two.
        for (name, place) in world() {
            for hour in (0..24).step_by(3) {
                let moment = moment + SignedDuration::from_hours(hour);
                let badi = BadiMoment::at(moment, &place).unwrap();
                let back = badi.local().and_location(&place).unwrap();
                assert!(
                    back.clone().earliest().as_ref() == Some(&badi)
                        || back.latest().as_ref() == Some(&badi),
                    "{name} {moment}"
                );
            }
        }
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
