use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{
    AYYAMIHA_DAY_1, BadiDateError, BadiDateLike, BadiDateOps, BadiMonth, BahaiHolyDay,
    HolyDayProviding, NaiveBadiDate, util::get_number_of_ayyamiha_days,
};

/// Bahá’í event occurring on a given `NaiveBadiDate`.
/// There can be more than one event for a given `NaiveBadiDate`, but not more than one of the same type.
#[derive(Debug, Copy, Clone, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum BahaiEvent {
    /// A Bahá’í Feast day (first day of the Badí’ month, except Ayyám-i-Há)
    Feast,
    /// A Bahá’í Fast day (all 19 days of the month of Ala)
    Fast,
    /// Ayyám-i-Há (Intercalary Days)
    AyyamIHa,
    /// A Bahá’í Holy Day
    HolyDay(BahaiHolyDay),
}

impl BahaiEvent {
    pub(crate) fn events_for_year(
        year: u16,
    ) -> Result<BTreeMap<u16, HashSet<BahaiEvent>>, BadiDateError> {
        let mut events: BTreeMap<u16, HashSet<BahaiEvent>> = BahaiHolyDay::map_holy_days(year)
            .map(|(d, h)| (d, HashSet::from_iter([BahaiEvent::HolyDay(h)])))
            .collect();
        for month in 1..=19 {
            let doy = NaiveBadiDate::new(year, BadiMonth::Month(month), 1)?.day_of_year();
            events.entry(doy).or_default().insert(BahaiEvent::Feast);
            if month == 19 {
                for day_offset in 0..=18 {
                    events
                        .entry(doy + day_offset)
                        .or_default()
                        .insert(BahaiEvent::Fast);
                }
            }
        }
        for doy in AYYAMIHA_DAY_1..AYYAMIHA_DAY_1 + get_number_of_ayyamiha_days(year) {
            events.entry(doy).or_default().insert(BahaiEvent::AyyamIHa);
        }
        Ok(events)
    }
}

/// Provides methods to get the current, previous, and next Bahá’í event(s)
pub trait BahaiEventsProviding: HolyDayProviding + BadiDateLike {
    /// Gets the event(s) for `self.day` if there is one
    fn events(&self) -> Option<HashSet<BahaiEvent>> {
        let mut events: HashSet<BahaiEvent> = HashSet::new();
        if let Some(holy_day) = self.holy_day() {
            events.insert(BahaiEvent::HolyDay(holy_day));
        }
        match self.month() {
            BadiMonth::AyyamIHa => {
                events.insert(BahaiEvent::AyyamIHa);
            }
            BadiMonth::Month(month) => {
                if self.day() == 1 {
                    events.insert(BahaiEvent::Feast);
                }
                if month == 19 {
                    events.insert(BahaiEvent::Fast);
                }
            }
        };
        if events.is_empty() {
            None
        } else {
            Some(events)
        }
    }

    /// Gets the next day with Bahá’í event(s) and the event(s) on that day.
    fn next_day_with_events(&self) -> Result<(Self, HashSet<BahaiEvent>), BadiDateError> {
        let mut next_day = self.add_days(1)?;
        for _ in 0..2 {
            let year = next_day.year();
            let events = BahaiEvent::events_for_year(year)?.split_off(&next_day.day_of_year());
            if let Some((doy, events)) = events.first_key_value() {
                return Ok((next_day.with_year_and_doy(year, *doy)?, events.clone()));
            }
            next_day = next_day.next_naw_ruz()?;
        }
        Err(BadiDateError::DateNotSupported)
    }

    /// Gets the previous day with Bahá’í event(s) and the event(s) on that day.
    fn previous_day_with_events(&self) -> Result<(Self, HashSet<BahaiEvent>), BadiDateError> {
        let mut prev_day = self.add_days(-1)?;
        for _ in 0..2 {
            let year = prev_day.year();
            let mut events = BahaiEvent::events_for_year(year)?;
            events.split_off(&prev_day.day_of_year().saturating_add(1));
            if let Some((doy, events)) = events.last_key_value() {
                return Ok((prev_day.with_year_and_doy(year, *doy)?, events.clone()));
            }
            prev_day = prev_day.with_year_and_doy(year, 1)?.add_days(-1)?;
        }
        Err(BadiDateError::DateNotSupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BadiMonth, BahaiHolyDay, NaiveBadiDate};

    /// Test that `events_for_year` returns expected events on key days.
    #[test]
    fn test_events_for_year_basic() {
        let year = 181;
        let events_map = BahaiEvent::events_for_year(year).expect("Should get events map");

        println!("events_map: {:?}", events_map);

        // 1) Check that Naw-Rúz (day_of_year = 1) has the correct holy day (NawRuz).
        //    Adjust the exact holy day enum variant if you have something like
        //    `BahaiHolyDay::NawRuz` or `BahaiHolyDay::NawRúz`.
        let day_1_events = events_map.get(&1).expect("day_of_year=1 should exist");
        // Expect HolyDay(NawRuz) in the set:
        assert!(
            day_1_events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)),
            "Naw-Rúz should be on day_of_year = 1"
        );
        // Also, day 1 is the start of a month, so Feast should be there too:
        assert!(
            day_1_events.contains(&BahaiEvent::Feast),
            "Feast should be on the first day of the month"
        );

        // 2) Check that the 19th month has the Fast for all 19 days.
        //    Let’s figure out the day_of_year for month 19, day 1:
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

        // 3) Check that Ayyám-i-Há is added for the correct range.
        //    If you have AYYAMIHA_DAY_1 set to some constant, ensure those days have AyyamIHa:
        for doy in AYYAMIHA_DAY_1..AYYAMIHA_DAY_1 + get_number_of_ayyamiha_days(year) {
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

    /// Test that a known date’s `events()` matches what we expect.
    #[test]
    fn test_badi_date_events_method() {
        // Example: Day 1 of the 1st month (Naw-Rúz)
        let date: NaiveBadiDate =
            NaiveBadiDate::new(181, BadiMonth::BAHA, 1).expect("Valid NaiveBadiDate");
        let events = date
            .events()
            .expect("Should have events on Naw-Rúz (first day of 1st month)");
        // Should contain both Feast and HolyDay(NawRuz):
        assert!(events.contains(&BahaiEvent::Feast));
        assert!(events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)));

        // Example: Middle of the year (e.g., day 10 of the 10th month),
        // likely no Holy Day, no Feast, no Fast, no AyyamIHa
        let date2 = NaiveBadiDate::new(181, BadiMonth::Month(10), 10).expect("Valid NaiveBadiDate");
        assert_eq!(
            date2.events(),
            None,
            "Likely no event on 10th month, 10th day"
        );

        let ridvan_1st =
            NaiveBadiDate::new(181, BadiMonth::JALAL, 13).expect("Valid NaiveBadiDate");
        let ridvan_1st_events = ridvan_1st
            .events()
            .expect("Should have events on 1st day of Ridvan");

        assert!(ridvan_1st_events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::Ridvan1st)));

        let birthday = NaiveBadiDate::new(181, BadiMonth::QUDRAT, 1).expect("Valid NaiveBadiDate");
        let birthday_events = birthday
            .events()
            .expect("Should have events on Birth of Baha'u'llah");
        assert!(birthday_events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::BirthOfBahaullah)));
        assert!(birthday_events.contains(&BahaiEvent::Feast));

        let ayyamiha =
            NaiveBadiDate::new(182, BadiMonth::AyyamIHa, 4).expect("Valid NaiveBadiDate");
        let ayyamiha_events = ayyamiha.events().expect("Should have events on Ayyám-i-Há");
        assert!(ayyamiha_events.contains(&BahaiEvent::AyyamIHa));
        assert_eq!(ayyamiha_events.len(), 1)
    }

    /// Test `next_day_with_events` logic.
    /// For instance, if we pick a date just before Naw-Rúz, it should jump to Naw-Rúz.
    #[test]
    fn test_next_day_with_events() {
        // Suppose we pick the very end of the previous year: e.g., year 180, month 19, day 19
        let last_day_prev_year = NaiveBadiDate::new(180, BadiMonth::Month(19), 19)
            .expect("should be valid last day of year 180");

        // The next day is year 181, day_of_year=1 => Naw-Rúz
        let (next_event_day, events) = last_day_prev_year
            .next_day_with_events()
            .expect("Should find an event after last day of year 180");

        // Check that next_event_day is actually Naw-Rúz of year 181
        assert_eq!(next_event_day.year(), 181);
        assert_eq!(next_event_day.month(), BadiMonth::Month(1));
        assert_eq!(next_event_day.day(), 1);
        // The events should contain Naw-Rúz (and Feast)
        assert!(events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)));
        assert!(events.contains(&BahaiEvent::Feast));
    }

    /// Test `previous_day_with_events` logic.
    /// For instance, if we pick day 2 of the year, the previous event day is day 1 (Naw-Rúz).
    #[test]
    fn test_previous_day_with_events() {
        // year 181, month=1, day=2
        let second_day = NaiveBadiDate::new(181, BadiMonth::Month(1), 2)
            .expect("should be valid second day of the year");

        let (prev_event_day, events) = second_day
            .previous_day_with_events()
            .expect("Should find an event before day=2");

        // We expect this to go to day=1 (Naw-Rúz).
        assert_eq!(prev_event_day.year(), 181);
        assert_eq!(prev_event_day.month(), BadiMonth::Month(1));
        assert_eq!(prev_event_day.day(), 1);

        // The events should contain Naw-Rúz (and Feast)
        assert!(events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)));
        assert!(events.contains(&BahaiEvent::Feast));
    }
}
