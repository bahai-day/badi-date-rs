use std::{fmt, str::FromStr};

use jiff::{
    Span, ToSpan, ZonedDateTime,
    civil::{Date, Time},
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    BadiArithmetic, BadiDate, BadiDateLike, BadiDateSeries, BadiMoment, Error, LocalMoments,
    Location, clock_regions::DEFAULT_SUNSET, error::InRange,
};

/// A Badí‘ date paired with a wall-clock time, without a location.
///
/// This is the Badí‘ counterpart to [`jiff::civil::DateTime`]. Use it for a
/// scheduled local clock time on a date, such as "19:00 on 1 Bahá", before
/// resolving it at a specific [`Location`].
///
/// Two values are equal when both their date and clock time match. This type
/// does not implement `Ord` because whether 19:00 comes before or after 12:00
/// on the same Badí‘ date depends on when sunset occurs at a given location.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BadiDateTime {
    date: BadiDate,
    time: Time,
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
    /// saving time), a wall-clock time on a Badí‘ date can occur once, twice,
    /// or not at all. A repeated civil day can produce three or more occurrences.
    /// All moments are returned in chronological order. See [`LocalMoments`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::CalculationFailed`] if the sunset calculation
    /// fails.
    pub fn and_location(&self, location: &Location) -> Result<LocalMoments<BadiMoment>, Error> {
        let (start, end) = self.date.sunsets(location)?;
        // The clock time on each day the clock did not skip, from the start to the
        // end: two days, or three across a day the clock skipped.
        let mut moments = Vec::new();
        for day in start
            .date()
            .series(1.day())
            .take_while(|day| *day <= end.date())
        {
            moments.extend(location.resolve(day, self.time)?);
        }
        moments.retain(|moment| {
            start.timestamp() <= moment.timestamp() && moment.timestamp() < end.timestamp()
        });
        moments.sort_by_key(|moment| moment.timestamp());
        moments.dedup_by_key(|moment| moment.timestamp());
        let at = |moment: ZonedDateTime| {
            BadiMoment::within(moment, location, self.date, start.clone(), end.clone())
        };
        Ok(match moments.as_slice() {
            [] => LocalMoments::None,
            [only] => LocalMoments::One(at(only.clone())),
            [earlier, later] => LocalMoments::Two {
                earlier: at(earlier.clone()),
                later: at(later.clone()),
            },
            _ => LocalMoments::Multiple(moments.into_iter().map(at).collect()),
        })
    }
}

impl fmt::Display for BadiDateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}T{}", self.date, self.time)
    }
}

/// Reads the plain text form that `Display` writes, such as
/// `"183-14-05T19:00:00"`: a date, `T`, and a clock time as Jiff reads it. Text
/// in another form is [`Error::DateTimeTextInvalid`]. That includes a UTC
/// offset or a time zone at the end, which Jiff's `DateTime` ignores: this type
/// has no place for one to belong to.
impl FromStr for BadiDateTime {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let in_clock_time = |byte: u8| byte.is_ascii_digit() || matches!(byte, b':' | b'.' | b',');
        let (date, _) = text
            .split_once('T')
            .filter(|(_, time)| time.bytes().all(in_clock_time))
            .ok_or_else(|| Error::DateTimeTextInvalid(text.to_string()))?;
        // The `T` goes to Jiff too: without it, Jiff refuses `1230` as maybe a
        // month and day.
        Ok(Self::new(date.parse()?, text[date.len()..].parse()?))
    }
}

#[cfg(feature = "serde")]
impl Serialize for BadiDateTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for BadiDateTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// Moves by days and larger units keep the clock time.
impl BadiDateLike for BadiDateTime {
    type Series = BadiDateSeries<Self>;

    fn series(&self, period: Span) -> Self::Series {
        BadiDateSeries::new(*self, period)
    }

    fn date(&self) -> BadiDate {
        BadiDateTime::date(self)
    }

    fn with_date(&self, date: BadiDate) -> Result<Self, Error> {
        Ok(Self::new(date, self.time))
    }

    fn checked_add<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, Error> {
        let amount = amount.into();
        self.with_date(amount.move_date(self.date)?)?
            .plus_time(amount)
    }

    fn checked_add_gregorian<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, Error> {
        let amount = amount.into();
        self.with_date(self.date.checked_add_gregorian(amount.calendar())?)?
            .plus_time(amount)
    }
}

impl BadiDateTime {
    /// This date and time moved by the hours and smaller units of `amount`,
    /// with the date changing at [`DEFAULT_SUNSET`].
    fn plus_time(self, amount: BadiArithmetic) -> Result<Self, Error> {
        if !amount.has_time() {
            return Ok(self);
        }
        // From that time to midnight, the clock is still on the Gregorian day
        // before the one the date ends on.
        let ends_on = Date::from(self.date);
        let day = if self.time < DEFAULT_SUNSET {
            ends_on
        } else {
            ends_on.yesterday().in_range()?
        };
        let moved = amount.move_clock(day.to_datetime(self.time))?;
        let ends_on = if moved.time() < DEFAULT_SUNSET {
            moved.date()
        } else {
            moved.date().tomorrow().in_range()?
        };
        Ok(Self::new(ends_on.try_into()?, moved.time()))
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
    use std::assert_matches;

    use jiff::{SignedDuration, Timestamp, ToSpan, civil::Time};

    use crate::{
        BadiDate, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth, Error, LocalMoments, Location,
        test_support::{cities, date_numbered as month, ending, location, moment, world},
    };

    fn time(hour: i8, minute: i8) -> Time {
        jiff::civil::time(hour, minute, 0, 0)
    }

    /// Ushuaia, Argentina, on UTC−3 all year; its sunset moves about two
    /// minutes a day in March and September.
    fn ushuaia() -> Location {
        location(
            -54.8019,
            -68.3030,
            jiff::tz::get!("America/Argentina/Ushuaia"),
        )
    }

    /// The moments `date` at `time` maps to in Ushuaia.
    fn moments(date: BadiDate, time: Time) -> LocalMoments<Timestamp> {
        date.and_time(time)
            .and_location(&ushuaia())
            .unwrap()
            .map(|moment| moment.zoned_date_time().timestamp())
    }

    // Sunset in Ushuaia, to the minute, from the US Naval Observatory
    // (`tests/data/usno-sun-times.tsv`). 1 Bahá 183 begins at 19:46 on
    // 20 March 2026 and ends at 19:43 the next day, so 19:44 is too early on
    // the first day and too late on the second. 1 Mas͟híyyat 183 begins at
    // 19:39 on 26 September and ends at 19:41 the next day, so 19:40 is on
    // the date both days. `Location::at` gives the same.
    #[test]
    fn one_two_or_none() {
        for (month, clock, expected) in [
            (
                BadiMonth::Baha,
                time(19, 0),
                LocalMoments::One(moment("2026-03-21T19:00:00-03:00")),
            ),
            (BadiMonth::Baha, time(19, 44), LocalMoments::None),
            (
                BadiMonth::Mashiyyat,
                time(19, 40),
                LocalMoments::Two {
                    earlier: moment("2026-09-26T19:40:00-03:00"),
                    later: moment("2026-09-27T19:40:00-03:00"),
                },
            ),
        ] {
            let date = BadiDate::new(183, month, 1).unwrap();
            assert_eq!(moments(date, clock), expected, "{clock} on {date}");
            let at = ushuaia().at(183, month, 1, clock).unwrap();
            let at = at.map(|moment| moment.zoned_date_time().timestamp());
            assert_eq!(at, expected, "{clock} on {date}");
        }
    }

    // A day not in the month is an error.
    #[test]
    fn at_invalid() {
        assert_matches!(
            Location::TEHRAN.at(183, BadiMonth::Jamal, 20, time(19, 0)),
            Err(Error::DayInvalid { day: 20, .. })
        );
    }

    // Noon is always on the Gregorian day the date ends on; so is midnight, and
    // the evening is the day before.
    #[test]
    fn noon_midnight_and_evening() {
        for (clock, expected) in [
            (time(12, 0), "2026-03-21T12:00:00-03:00"),
            (time(0, 0), "2026-03-21T00:00:00-03:00"),
            (time(21, 0), "2026-03-20T21:00:00-03:00"),
        ] {
            assert_eq!(
                moments(month(183, 1, 1), clock),
                LocalMoments::One(moment(expected))
            );
        }
    }

    // Daylight-saving changes in 2026: a clock time the change skips never
    // happens, and one it repeats happens twice. Lord Howe Island's clock
    // moves by only 30 minutes.
    #[test]
    fn daylight_saving() {
        let sydney = location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney"));
        let lord_howe = location(-31.5553, 159.0821, jiff::tz::get!("Australia/Lord_Howe"));
        let berlin = location(52.52, 13.405, jiff::tz::get!("Europe/Berlin"));
        let new_york = location(40.7128, -74.0060, jiff::tz::get!("America/New_York"));
        // The place, the skipped time, the repeated time and its two moments.
        let cases = [
            (
                new_york,
                ("2026-03-08", time(2, 30)),
                ("2026-11-01", time(1, 30)),
                ["2026-11-01T05:30:00Z", "2026-11-01T06:30:00Z"],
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
                    .map(|moment| moment.zoned_date_time().timestamp())
            };
            assert_eq!(at(skipped_on, skipped), LocalMoments::None, "{place:?}");
            assert_eq!(
                at(repeated_on, repeated),
                LocalMoments::Two {
                    earlier: moment(early),
                    later: moment(late),
                },
                "{place:?}"
            );
        }
    }

    // Everywhere: when the sun sets later than the evening before, the clock
    // times between the two sunsets happen twice on the date; when it sets
    // earlier, never.
    #[test]
    fn between_the_two_sunsets_twice_or_never() {
        for (city, place) in cities() {
            for day in ["2026-04-28", "2026-09-27"] {
                let date = ending(day);
                let start = date.start(&place).time();
                let end = date.end(&place).unwrap().time();
                let halfway = start + start.duration_until(end) / 2;
                let found = date.and_time(halfway).and_location(&place).unwrap();
                let expected = if start < end { 2 } else { 0 };
                let count = found.into_iter().count();
                assert_eq!(count, expected, "{city} {day}: {start} to {end}");
            }
        }
    }

    // In Norway the day begins at 18:00 on the clock.
    #[test]
    fn far_north() {
        let tromso = location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"));
        let date = ending("2026-06-21");
        for (clock, expected) in [
            (time(19, 0), "2026-06-20T19:00:00+02:00"),
            (time(17, 0), "2026-06-21T17:00:00+02:00"),
            (time(18, 0), "2026-06-20T18:00:00+02:00"),
        ] {
            let found = date.and_time(clock).and_location(&tromso).unwrap();
            assert_eq!(
                found.map(|moment| moment.zoned_date_time().timestamp()),
                LocalMoments::One(moment(expected))
            );
        }
    }

    // A moment drops its location to give a date and clock time, and comes
    // back.
    #[test]
    fn from_a_moment_and_back() {
        let moment = moment("2026-03-20T21:00:00-03:00");
        let badi = BadiMoment::at(moment, &ushuaia()).unwrap();
        let local = badi.local();
        assert_eq!(local.date(), month(183, 1, 1));
        assert_eq!(local.time(), time(21, 0));
        assert_eq!(
            local.and_location(&ushuaia()).unwrap(),
            LocalMoments::One(badi)
        );
        // Everywhere, every three hours through a day: the moment is among
        // those returned.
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

    // Whole days, keeping the clock time.
    #[test]
    fn add_days_keeps_the_clock_time() {
        let start = month(183, 3, 1).and_time(time(19, 0));
        assert_eq!(
            start.checked_add(1.day()).unwrap(),
            month(183, 3, 2).and_time(time(19, 0))
        );
        assert_eq!(
            start.checked_sub(39.days()).unwrap(),
            month(182, 19, 19).and_time(time(19, 0))
        );
        assert_matches!(
            month(1155, 19, 19)
                .and_time(time(19, 0))
                .checked_add(1.day()),
            Err(_)
        );
    }

    // Equal when the date and the clock time match.
    #[test]
    fn equality() {
        let a = BadiDateTime::new(month(183, 3, 1), time(19, 0));
        assert_eq!(a, month(183, 3, 1).and_time(time(19, 0)));
        assert_ne!(a, month(183, 3, 1).and_time(time(19, 1)));
        assert_ne!(a, month(183, 3, 2).and_time(time(19, 0)));
    }

    // Deserializing checks a value the same way as creating it.
    #[cfg(feature = "serde")]
    #[test]
    fn serde_checks_the_date() {
        let a = month(183, 3, 1).and_time(time(19, 0));
        let json = serde_json::to_string(&a).unwrap();
        assert_eq!(serde_json::from_str::<BadiDateTime>(&json).unwrap(), a);
        let bad = json.replace("183-03-01", "183-03-20");
        assert_ne!(bad, json);
        assert_matches!(serde_json::from_str::<BadiDateTime>(&bad), Err(_));
    }
}
