use std::collections::{BTreeMap, BTreeSet};

use chrono::{Months, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::{
    AYYAMIHA_DAY_1, BadiDateError, BadiDateLike, BadiMonth, BahaiHolyDay, NaiveBadiDate,
    badi_year::ayyamiha_days,
};

/// Bahá’í event occurring on a given `NaiveBadiDate`.
/// There can be more than one event for a given `NaiveBadiDate`, but not more than one of the same type.
#[derive(Debug, Copy, Clone, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum BahaiEvent {
    /// A Bahá’í Feast day (first day of the Badí‘ month, except Ayyám-i-Há)
    Feast,
    /// A Bahá’í Fast day (all 19 days of the month of Ala)
    Fast,
    /// Ayyám-i-Há (Intercalary Days)
    AyyamIHa,
    /// A Bahá’í Holy Day
    HolyDay(BahaiHolyDay),
}

impl BahaiEvent {
    /// The days from `from` to `to`, both included, that have events, each
    /// with its events. Empty if `to` is before `from`.
    pub fn between(
        from: &NaiveBadiDate,
        to: &NaiveBadiDate,
    ) -> Vec<(NaiveBadiDate, BTreeSet<BahaiEvent>)> {
        from.iter_days()
            .take_while(|day| day <= to)
            .filter_map(|day| day.events().map(|events| (day, events)))
            .collect()
    }

    /// The days of a Badí‘ month, or of Ayyám-i-Há, that have events, each
    /// with its events.
    pub fn in_month(
        year: u16,
        month: BadiMonth,
    ) -> Result<Vec<(NaiveBadiDate, BTreeSet<BahaiEvent>)>, BadiDateError> {
        let first = NaiveBadiDate::new(year, month, 1)?;
        let last = NaiveBadiDate::new(year, month, month.number_of_days(year)?)?;
        Ok(Self::between(&first, &last))
    }

    /// The days of a Gregorian month that have events, each with its events,
    /// by the Badí‘ date that ends on each day ("Conversions" in
    /// `docs/design.md`). The whole month must be in the supported range.
    pub fn in_gregorian_month(
        year: i32,
        month: u32,
    ) -> Result<Vec<(NaiveBadiDate, BTreeSet<BahaiEvent>)>, BadiDateError> {
        if !(1..=12).contains(&month) {
            return Err(BadiDateError::GregorianMonthInvalid(month));
        }
        let first =
            NaiveDate::from_ymd_opt(year, month, 1).ok_or(BadiDateError::DateNotSupported)?;
        let last = first
            .checked_add_months(Months::new(1))
            .and_then(|next| next.pred_opt())
            .ok_or(BadiDateError::DateNotSupported)?;
        Ok(Self::between(
            &NaiveBadiDate::try_from(first)?,
            &NaiveBadiDate::try_from(last)?,
        ))
    }

    pub(crate) fn events_for_year(
        year: u16,
    ) -> Result<BTreeMap<u16, BTreeSet<BahaiEvent>>, BadiDateError> {
        let mut events: BTreeMap<u16, BTreeSet<BahaiEvent>> = BahaiHolyDay::map_holy_days(year)?
            .into_iter()
            .map(|(d, h)| (d, BTreeSet::from_iter([BahaiEvent::HolyDay(h)])))
            .collect();
        for &month in BadiMonth::ALL {
            if month == BadiMonth::AyyamIHa {
                continue;
            }
            let doy = NaiveBadiDate::new(year, month, 1)?.day_of_year();
            events.entry(doy).or_default().insert(BahaiEvent::Feast);
            if month == BadiMonth::Ala {
                for day_offset in 0..=18 {
                    events
                        .entry(doy + day_offset)
                        .or_default()
                        .insert(BahaiEvent::Fast);
                }
            }
        }
        for doy in AYYAMIHA_DAY_1..AYYAMIHA_DAY_1 + ayyamiha_days(year)? {
            events.entry(doy).or_default().insert(BahaiEvent::AyyamIHa);
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BadiMonth, BahaiHolyDay, NaiveBadiDate};

    // `events_for_year` on key days.
    #[test]
    fn test_events_for_year_basic() {
        let year = 181;
        let events_map = BahaiEvent::events_for_year(year).expect("Should get events map");

        // 1) Naw-Rúz is day 1 of the year.
        let day_1_events = events_map.get(&1).expect("day_of_year=1 should exist");
        assert!(
            day_1_events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)),
            "Naw-Rúz should be on day_of_year = 1"
        );
        // Day 1 is the first of a month, so it is also a Feast.
        assert!(
            day_1_events.contains(&BahaiEvent::Feast),
            "Feast should be on the first day of the month"
        );

        // 2) All 19 days of the 19th month are Fast days.
        let fast_start = NaiveBadiDate::new(year, BadiMonth::LOFTINESS, 1)
            .expect("19th month start should be valid")
            .day_of_year();
        for offset in 0..=18 {
            let day = fast_start + offset;
            let day_events = events_map
                .get(&day)
                .unwrap_or_else(|| panic!("day_of_year={} should have events", day));
            assert!(
                day_events.contains(&BahaiEvent::Fast),
                "All 19 days of 19th month should have the Fast"
            );
        }

        // 3) Every day of Ayyám-i-Há has the Ayyám-i-Há event.
        for doy in AYYAMIHA_DAY_1..AYYAMIHA_DAY_1 + ayyamiha_days(year).unwrap() {
            let day_events = events_map
                .get(&doy)
                .unwrap_or_else(|| panic!("day_of_year={} should have events for Ayyám-i-Há", doy));
            assert!(
                day_events.contains(&BahaiEvent::AyyamIHa),
                "Ayyám-i-Há should be on day_of_year={}",
                doy
            );
        }
    }

    // `events()` on known dates.
    #[test]
    fn test_badi_date_events_method() {
        // Naw-Rúz, the first day of the first month.
        let date: NaiveBadiDate =
            NaiveBadiDate::new(181, BadiMonth::Baha, 1).expect("Valid NaiveBadiDate");
        let events = date
            .events()
            .expect("Should have events on Naw-Rúz (first day of 1st month)");
        assert!(events.contains(&BahaiEvent::Feast));
        assert!(events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)));

        // 10 ‘Izzat (10th month) has no event.
        let date2 = NaiveBadiDate::new(181, BadiMonth::Izzat, 10).expect("Valid NaiveBadiDate");
        assert_eq!(date2.events(), None, "no event on 10 ‘Izzat");

        let ridvan_1st =
            NaiveBadiDate::new(181, BadiMonth::Jalal, 13).expect("Valid NaiveBadiDate");
        let ridvan_1st_events = ridvan_1st
            .events()
            .expect("Should have events on 1st day of Riḍván");

        assert!(ridvan_1st_events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::Ridvan1st)));

        let birthday = NaiveBadiDate::new(181, BadiMonth::Qudrat, 1).expect("Valid NaiveBadiDate");
        let birthday_events = birthday
            .events()
            .expect("Should have events on Birth of Bahá’u’lláh");
        assert!(birthday_events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::BirthOfBahaullah)));
        assert!(birthday_events.contains(&BahaiEvent::Feast));

        let ayyamiha =
            NaiveBadiDate::new(182, BadiMonth::AyyamIHa, 4).expect("Valid NaiveBadiDate");
        let ayyamiha_events = ayyamiha.events().expect("Should have events on Ayyám-i-Há");
        assert!(ayyamiha_events.contains(&BahaiEvent::AyyamIHa));
        assert_eq!(ayyamiha_events.len(), 1)
    }

    // The events of a day are a sorted set, so they always come in the same
    // order: Feast, Fast, Ayyám-i-Há, then Holy Days.
    #[test]
    fn events_are_sorted() {
        let naw_ruz = NaiveBadiDate::new(181, BadiMonth::Baha, 1).unwrap();
        let events: std::collections::BTreeSet<BahaiEvent> = naw_ruz.events().unwrap();
        assert_eq!(
            events.into_iter().collect::<Vec<_>>(),
            [BahaiEvent::Feast, BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)]
        );
        let (_, events) = naw_ruz.next_day_with_events().unwrap();
        let _: std::collections::BTreeSet<BahaiEvent> = events;
        let (_, events) = naw_ruz.previous_day_with_events().unwrap();
        let _: std::collections::BTreeSet<BahaiEvent> = events;
    }

    // From the last day of 180 BE, the next day with events is Naw-Rúz 181,
    // which is also a Feast.
    #[test]
    fn test_next_day_with_events() {
        let last_day_prev_year = NaiveBadiDate::new(180, BadiMonth::Ala, 19)
            .expect("should be valid last day of year 180");
        let (next_event_day, events) = last_day_prev_year
            .next_day_with_events()
            .expect("Should find an event after last day of year 180");
        assert_eq!(next_event_day.year(), 181);
        assert_eq!(next_event_day.month(), BadiMonth::Baha);
        assert_eq!(next_event_day.day(), 1);
        assert!(events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)));
        assert!(events.contains(&BahaiEvent::Feast));
    }

    // From the second day of 181 BE, the previous day with events is
    // Naw-Rúz, which is also a Feast.
    #[test]
    fn test_previous_day_with_events() {
        let second_day = NaiveBadiDate::new(181, BadiMonth::Baha, 2)
            .expect("should be valid second day of the year");
        let (prev_event_day, events) = second_day
            .previous_day_with_events()
            .expect("Should find an event before day=2");
        assert_eq!(prev_event_day.year(), 181);
        assert_eq!(prev_event_day.month(), BadiMonth::Baha);
        assert_eq!(prev_event_day.day(), 1);
        assert!(events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)));
        assert!(events.contains(&BahaiEvent::Feast));
    }
}
