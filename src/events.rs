use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::{BadiDate, BadiDateError, BadiDateLike, BadiMonth, BahaiHolyDay};

/// A Bahá’í event on a date ([`BadiDateLike::events`]). A date can have
/// several, each at most once; they sort in the order written here, Holy
/// Days last.
#[derive(Debug, Copy, Clone, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum BahaiEvent {
    /// A Feast: the first day of a month (Ayyám-i-Há has none).
    Feast,
    /// A day of the Fast: each of the 19 days of ‘Alá’.
    Fast,
    /// A day of Ayyám-i-Há, the intercalary days.
    AyyamIHa,
    /// A Holy Day.
    HolyDay(BahaiHolyDay),
}

impl BahaiEvent {
    /// The days from `from` to `to`, both included, that have events, each
    /// with its events. Empty if `to` is before `from`.
    pub fn between(from: BadiDate, to: BadiDate) -> Vec<(BadiDate, BTreeSet<BahaiEvent>)> {
        from.iter_days()
            .take_while(|day| *day <= to)
            .map(|day| (day, day.events()))
            .filter(|(_, events)| !events.is_empty())
            .collect()
    }

    /// The days of a Badí‘ month, or of Ayyám-i-Há, that have events, each
    /// with its events.
    pub fn in_month(
        year: u16,
        month: BadiMonth,
    ) -> Result<Vec<(BadiDate, BTreeSet<BahaiEvent>)>, BadiDateError> {
        let first = BadiDate::new(year, month, 1)?;
        let last = BadiDate::new(year, month, month.number_of_days(year)?)?;
        Ok(Self::between(first, last))
    }

    /// The days of a Gregorian month that have events, each with its events,
    /// by the Badí‘ date that ends on each day ("Conversions" in
    /// `docs/design.md`). The whole month must be in the supported range.
    pub fn in_gregorian_month(
        year: i32,
        month: u32,
    ) -> Result<Vec<(BadiDate, BTreeSet<BahaiEvent>)>, BadiDateError> {
        if !(1..=12).contains(&month) {
            return Err(BadiDateError::GregorianMonthInvalid(month));
        }
        let year = i16::try_from(year).map_err(|_| BadiDateError::DateNotSupported)?;
        let first = Date::new(year, month as i8, 1).map_err(BadiDateError::from_jiff_range)?;
        let last = first.last_of_month();
        Ok(Self::between(
            BadiDate::try_from(first)?,
            BadiDate::try_from(last)?,
        ))
    }

    /// The events of a year, by day of the year.
    pub(crate) fn events_for_year(
        year: u16,
    ) -> Result<BTreeMap<u16, BTreeSet<BahaiEvent>>, BadiDateError> {
        let mut events: BTreeMap<u16, BTreeSet<BahaiEvent>> = BahaiHolyDay::days_of_year(year)?
            .into_iter()
            .map(|(day, holy_day)| (day, BTreeSet::from([BahaiEvent::HolyDay(holy_day)])))
            .collect();
        for &month in BadiMonth::ALL {
            let first = BadiDate::new(year, month, 1)?.day_of_year();
            let days = first..first + month.number_of_days(year)?;
            match month {
                BadiMonth::AyyamIHa => {
                    for day in days {
                        events.entry(day).or_default().insert(BahaiEvent::AyyamIHa);
                    }
                }
                BadiMonth::Ala => {
                    events.entry(first).or_default().insert(BahaiEvent::Feast);
                    for day in days {
                        events.entry(day).or_default().insert(BahaiEvent::Fast);
                    }
                }
                _ => {
                    events.entry(first).or_default().insert(BahaiEvent::Feast);
                }
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    // The official events in a date range, a Badí‘ month and a Gregorian month.
    // Answers are written out from the Holy Day dates and the World Centre
    // table (`docs/sources/README.md`).

    use std::collections::BTreeSet;

    use crate::{BadiDate, BadiDateError, BadiDateLike, BadiMonth, BahaiEvent, BahaiHolyDay};

    fn date(year: u16, month: BadiMonth, day: u16) -> BadiDate {
        BadiDate::new(year, month, day).unwrap()
    }

    fn set<const N: usize>(events: [BahaiEvent; N]) -> BTreeSet<BahaiEvent> {
        BTreeSet::from(events)
    }

    fn gregorian(text: &str) -> Date {
        text.parse().unwrap()
    }

    // Jalál 183: its Feast and the First Day of Riḍván on 13 Jalál.
    #[test]
    fn badi_month_jalal() {
        assert_eq!(
            BahaiEvent::in_month(183, BadiMonth::Jalal).unwrap(),
            [
                (date(183, BadiMonth::Jalal, 1), set([BahaiEvent::Feast])),
                (
                    date(183, BadiMonth::Jalal, 13),
                    set([BahaiEvent::HolyDay(BahaiHolyDay::Ridvan1st)])
                ),
            ]
        );
    }

    // Ayyám-i-Há 183 has 4 days, 26 February to 1 March 2027 in the World
    // Centre table.
    #[test]
    fn badi_month_ayyamiha() {
        let days = BahaiEvent::in_month(183, BadiMonth::AyyamIHa).unwrap();
        assert_eq!(days.len(), 4);
        assert_eq!(Date::from(days[0].0), gregorian("2027-02-26"));
        assert_eq!(Date::from(days[3].0), gregorian("2027-03-01"));
        assert!(days.iter().all(|(_, e)| *e == set([BahaiEvent::AyyamIHa])));
    }

    // ‘Alá’ 183: all 19 days are the Fast; the first is also its Feast.
    #[test]
    fn badi_month_ala() {
        let days = BahaiEvent::in_month(183, BadiMonth::Ala).unwrap();
        assert_eq!(days.len(), 19);
        assert_eq!(days[0].1, set([BahaiEvent::Feast, BahaiEvent::Fast]));
        assert!(days[1..].iter().all(|(_, e)| *e == set([BahaiEvent::Fast])));
    }

    // November 2026: the Feasts of Qudrat and Qawl, the Twin Holy Birthdays
    // (World Centre table, 183 BE), the Day of the Covenant (26 November) and
    // the Ascension of ‘Abdu’l-Bahá (28 November).
    #[test]
    fn gregorian_month_november_2026() {
        let days: Vec<(Date, BTreeSet<BahaiEvent>)> = BahaiEvent::in_gregorian_month(2026, 11)
            .unwrap()
            .into_iter()
            .map(|(d, e)| (Date::from(d), e))
            .collect();
        assert_eq!(
            days,
            [
                (gregorian("2026-11-04"), set([BahaiEvent::Feast])),
                (
                    gregorian("2026-11-10"),
                    set([BahaiEvent::HolyDay(BahaiHolyDay::BirthOfTheBab)])
                ),
                (
                    gregorian("2026-11-11"),
                    set([BahaiEvent::HolyDay(BahaiHolyDay::BirthOfBahaullah)])
                ),
                (gregorian("2026-11-23"), set([BahaiEvent::Feast])),
                (
                    gregorian("2026-11-26"),
                    set([BahaiEvent::HolyDay(BahaiHolyDay::DayOfTheCovenant)])
                ),
                (
                    gregorian("2026-11-28"),
                    set([BahaiEvent::HolyDay(BahaiHolyDay::AscensionOfAbdulBaha)])
                ),
            ]
        );
    }

    // February 2027 ends inside Ayyám-i-Há 183, which starts on 26 February
    // (World Centre table): its last three days are Ayyám-i-Há.
    #[test]
    fn gregorian_month_ends_in_ayyamiha() {
        let days = BahaiEvent::in_gregorian_month(2027, 2).unwrap();
        let ayyamiha: Vec<Date> = days
            .into_iter()
            .filter(|(_, e)| e.contains(&BahaiEvent::AyyamIHa))
            .map(|(d, _)| Date::from(d))
            .collect();
        assert_eq!(
            ayyamiha,
            [
                gregorian("2027-02-26"),
                gregorian("2027-02-27"),
                gregorian("2027-02-28")
            ]
        );
    }

    // A whole year: 19 Feasts, 11 Holy Days, 19 days of the Fast and, in
    // 183 BE, 4 days of Ayyám-i-Há.
    #[test]
    fn range_over_a_year() {
        let days =
            BahaiEvent::between(date(183, BadiMonth::Baha, 1), date(183, BadiMonth::Ala, 19));
        let count = |event: fn(&BahaiEvent) -> bool| {
            days.iter()
                .flat_map(|(_, e)| e.iter())
                .filter(|e| event(e))
                .count()
        };
        assert_eq!(count(|e| *e == BahaiEvent::Feast), 19);
        assert_eq!(count(|e| matches!(e, BahaiEvent::HolyDay(_))), 11);
        assert_eq!(count(|e| *e == BahaiEvent::Fast), 19);
        assert_eq!(count(|e| *e == BahaiEvent::AyyamIHa), 4);
    }

    // Across Naw-Rúz: the last day of the Fast, then Naw-Rúz. A range that
    // ends before it starts is empty.
    #[test]
    fn range_across_naw_ruz() {
        let from = date(182, BadiMonth::Ala, 19);
        let to = date(183, BadiMonth::Baha, 2);
        assert_eq!(
            BahaiEvent::between(from, to),
            [
                (from, set([BahaiEvent::Fast])),
                (
                    date(183, BadiMonth::Baha, 1),
                    set([BahaiEvent::Feast, BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)])
                ),
            ]
        );
        assert!(BahaiEvent::between(to, from).is_empty());
    }

    // Bad input: a Gregorian month past 12, and a Gregorian month partly
    // before 1 BE.
    #[test]
    fn bad_input_is_err() {
        assert!(matches!(
            BahaiEvent::in_gregorian_month(2026, 13),
            Err(BadiDateError::GregorianMonthInvalid(13))
        ));
        assert!(matches!(
            BahaiEvent::in_gregorian_month(1844, 3),
            Err(BadiDateError::DateNotSupported)
        ));
    }

    // The events of a year, by day of the year: Naw-Rúz is day 1 and a Feast;
    // all 19 days of ‘Alá’ are the Fast; each day of Ayyám-i-Há has its event;
    // nothing lies past the last day.
    #[test]
    fn events_for_year() {
        let year = 181;
        let events = BahaiEvent::events_for_year(year).unwrap();
        assert_eq!(
            events[&1],
            set([BahaiEvent::Feast, BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)])
        );
        let ala_1 = date(year, BadiMonth::Ala, 1).day_of_year();
        for day in ala_1..ala_1 + 19 {
            assert!(events[&day].contains(&BahaiEvent::Fast), "{day}");
        }
        let ayyamiha_1 = date(year, BadiMonth::AyyamIHa, 1).day_of_year();
        for day in ayyamiha_1..ala_1 {
            assert_eq!(events[&day], set([BahaiEvent::AyyamIHa]), "{day}");
        }
        assert!(!events.contains_key(&(ala_1 + 19)));
    }

    // The events of a day are a sorted set, so they always come in the same
    // order: Feast, Fast, Ayyám-i-Há, then Holy Days.
    #[test]
    fn events_are_sorted() {
        let naw_ruz = date(181, BadiMonth::Baha, 1);
        let events: BTreeSet<BahaiEvent> = naw_ruz.events();
        assert_eq!(
            events.into_iter().collect::<Vec<_>>(),
            [BahaiEvent::Feast, BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)]
        );
        let ala_1: Vec<BahaiEvent> = date(183, BadiMonth::Ala, 1).events().into_iter().collect();
        assert_eq!(ala_1, [BahaiEvent::Feast, BahaiEvent::Fast]);
    }

    // A day with no Feast, Holy Day, Fast or Ayyám-i-Há has an empty set:
    // 2 Bahá, the day after Naw-Rúz.
    #[test]
    fn a_day_without_events_is_empty() {
        assert!(date(183, BadiMonth::Baha, 2).events().is_empty());
    }
}
