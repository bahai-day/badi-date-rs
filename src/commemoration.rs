use jiff::{SignedDuration, civil::Time};

use crate::{BadiMoment, BahaiHolyDay};

/// A Holy Day with its commemoration rule and, at a location, the exact time.
///
/// Returned by [`BadiDateLike::holy_day`](crate::BadiDateLike::holy_day),
/// [`BahaiHolyDay::commemoration`] and [`Location::holy_day`](crate::Location::holy_day).
/// "Commemoration" is the term used in the letters of the Universal House
/// of Justice (8 February 2012, [*Messages* ¶184.2–184.3](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/muhj-2001-2022/muhj-2001-2022.pdf#page=453)).
#[derive(Clone, Debug)]
pub struct Commemoration {
    holy_day: BahaiHolyDay,
    rule: CommemorationRule,
    moment: Option<BadiMoment>,
}

/// When a Holy Day is commemorated.
///
/// Source: letter written on behalf of the Universal House of Justice to an
/// individual, 8 February 2012 (*Messages from the Universal House of Justice,
/// 2001–2022*, ¶184.2–184.3,
/// [PDF page 453](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/muhj-2001-2022/muhj-2001-2022.pdf#page=453),
/// retrieved 2026-12-29). Times are "at local standard time, rather than
/// daylight saving time"; on other anniversaries the friends may gather "at
/// any time during the day they find convenient".
///
/// See also the letters of 15 March 1992 and 25 May 1997, quoted in the
/// official New Zealand NSA *Guidelines for Local Spiritual Assemblies*,
/// ch. 8 ([PDF](https://guidelines.bahai.org.nz/wp-content/uploads/2022/07/GLSA-08-Holy-Days.pdf)):
/// hours "measured according to standard time".
#[derive(Clone, Debug, PartialEq)]
pub enum CommemorationRule {
    /// The friends may gather at any time during the day: Naw-Rúz, the Ninth
    /// and Twelfth Days of Riḍván, the Birth of the Báb, the Birth of
    /// Bahá'u'lláh and the Day of the Covenant.
    AllDay,

    /// A set standard-time hour: the First Day of Riḍván (about 15:00), the
    /// Ascension of Bahá'u'lláh (3:00), the Martyrdom of the Báb (about
    /// noon) and the Ascension of 'Abdu'l-Bahá (1:00).
    ///
    /// "About" is the wording of the letters (15 March 1992, 25 May 1997);
    /// the time stored here is the standard-time hour the letters name. At a
    /// location, the clock shifts by the daylight-saving offset (1 hour in
    /// most places, 30 minutes in others).
    StandardTime(Time),

    /// A duration after sunset: the Declaration of the Báb (about 2 hours
    /// after sunset, from Shoghi Effendi's letter of 12 August 1944,
    /// *Unfolding Destiny* p. 170).
    AfterSunset(SignedDuration),
}

impl Commemoration {
    /// The Holy Day.
    pub fn holy_day(&self) -> BahaiHolyDay {
        self.holy_day
    }

    /// When this Holy Day is commemorated.
    pub fn rule(&self) -> &CommemorationRule {
        &self.rule
    }

    /// The exact time of the commemoration at a location, or `None` without
    /// a location or when the rule is [`CommemorationRule::AllDay`].
    pub fn moment(&self) -> Option<&BadiMoment> {
        self.moment.as_ref()
    }

    /// Creates a `Commemoration` without a location (no moment).
    pub(crate) fn without_moment(holy_day: BahaiHolyDay) -> Self {
        Self {
            holy_day,
            rule: holy_day.commemoration_rule(),
            moment: None,
        }
    }

    /// Creates a `Commemoration` with a computed moment.
    pub(crate) fn with_moment(holy_day: BahaiHolyDay, moment: BadiMoment) -> Self {
        Self {
            holy_day,
            rule: holy_day.commemoration_rule(),
            moment: Some(moment),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use jiff::{SignedDuration, civil::Time};

    use crate::{
        BadiDate, BadiDateLike, BadiDateTime, BadiMonth, BahaiHolyDay,
        test_support::{cities, ending, location},
    };

    use super::CommemorationRule;

    // Every Holy Day maps to its documented rule.
    // Source: UHJ letter of 8 February 2012, ¶184.2–184.3.
    #[test]
    fn each_holy_day_has_the_right_rule() {
        use BahaiHolyDay::*;
        use CommemorationRule::*;

        let cases: Vec<(BahaiHolyDay, CommemorationRule)> = vec![
            (NawRuz, AllDay),
            (Ridvan1st, StandardTime(Time::constant(15, 0, 0, 0))),
            (Ridvan9th, AllDay),
            (Ridvan12th, AllDay),
            (
                DeclarationOfTheBab,
                AfterSunset(SignedDuration::from_hours(2)),
            ),
            (
                AscensionOfBahaullah,
                StandardTime(Time::constant(3, 0, 0, 0)),
            ),
            (MartyrdomOfTheBab, StandardTime(Time::constant(12, 0, 0, 0))),
            (BirthOfTheBab, AllDay),
            (BirthOfBahaullah, AllDay),
            (DayOfTheCovenant, AllDay),
            (
                AscensionOfAbdulBaha,
                StandardTime(Time::constant(1, 0, 0, 0)),
            ),
        ];
        // Every Holy Day is covered.
        assert_eq!(cases.len(), BahaiHolyDay::ALL.len());
        for (holy_day, expected_rule) in cases {
            let commemoration = holy_day.commemoration();
            assert_eq!(commemoration.holy_day(), holy_day);
            assert_eq!(*commemoration.rule(), expected_rule, "{holy_day:?}");
            assert!(commemoration.moment().is_none(), "{holy_day:?}");
        }
    }

    // `BadiDate::holy_day()` returns a `Commemoration` with the right holy day
    // and rule, and no moment (since there is no location).
    #[test]
    fn badi_date_holy_day_returns_commemoration() {
        let ridvan_1 = BadiDate::new(183, BadiMonth::Jalal, 13).unwrap();
        let commemoration = ridvan_1.holy_day().expect("First Day of Riḍván");
        assert_eq!(commemoration.holy_day(), BahaiHolyDay::Ridvan1st);
        assert_eq!(
            *commemoration.rule(),
            CommemorationRule::StandardTime(Time::constant(15, 0, 0, 0))
        );
        assert!(commemoration.moment().is_none());

        // Not a Holy Day.
        let ordinary = BadiDate::new(183, BadiMonth::Jalal, 14).unwrap();
        assert!(ordinary.holy_day().is_none());
    }

    // `BadiMoment::holy_day()` returns a `Commemoration` with moment filled in
    // for StandardTime and AfterSunset, and `None` for AllDay.
    #[test]
    fn badi_moment_holy_day_fills_in_moment() {
        let london = cities()
            .into_iter()
            .find(|(name, _)| *name == "London")
            .unwrap()
            .1;

        // Ascension of Bahá'u'lláh (3:00 standard) in 183 BE.
        let ascension_date = BahaiHolyDay::AscensionOfBahaullah.badi_date(183).unwrap();
        let moment = ascension_date.start(&london);
        let commemoration = moment.holy_day().expect("Ascension of Bahá'u'lláh");
        assert_eq!(commemoration.holy_day(), BahaiHolyDay::AscensionOfBahaullah);
        let time_moment = commemoration.moment().expect("StandardTime has a moment");
        // 3:00 standard. London in May is BST (UTC+1), so the clock reads 4:00.
        assert_eq!(time_moment.time().hour(), 4);
        assert_eq!(time_moment.time().minute(), 0);

        // Naw-Rúz (AllDay) has no moment even with a location.
        let naw_ruz_date = BahaiHolyDay::NawRuz.badi_date(183).unwrap();
        let moment = naw_ruz_date.start(&london);
        let commemoration = moment.holy_day().expect("Naw-Rúz");
        assert!(commemoration.moment().is_none(), "AllDay has no moment");
    }

    // `Location::holy_day()` returns a `Commemoration` with the moment.
    #[test]
    fn location_holy_day_gives_moment() {
        let tokyo = cities()
            .into_iter()
            .find(|(name, _)| *name == "Tokyo")
            .unwrap()
            .1;

        // Martyrdom of the Báb: noon standard time, 183 BE.
        let commemoration = tokyo
            .holy_day(BahaiHolyDay::MartyrdomOfTheBab, 183)
            .unwrap();
        assert_eq!(commemoration.holy_day(), BahaiHolyDay::MartyrdomOfTheBab);
        let moment = commemoration.moment().expect("StandardTime has a moment");
        // Japan does not observe DST; standard noon = 12:00 on the clock.
        assert_eq!(moment.time().hour(), 12);
        assert_eq!(moment.time().minute(), 0);
    }

    // Declaration of the Báb: 2 hours after sunset.
    #[test]
    fn declaration_of_the_bab_after_sunset() {
        let berlin = cities()
            .into_iter()
            .find(|(name, _)| *name == "Berlin")
            .unwrap()
            .1;

        let commemoration = berlin
            .holy_day(BahaiHolyDay::DeclarationOfTheBab, 183)
            .unwrap();
        assert_eq!(commemoration.holy_day(), BahaiHolyDay::DeclarationOfTheBab);
        let moment = commemoration.moment().expect("AfterSunset has a moment");

        // The moment is 2 hours after the sunset that starts the Badí' day.
        let declaration_date = BahaiHolyDay::DeclarationOfTheBab.badi_date(183).unwrap();
        let start = declaration_date.start(&berlin);
        let expected = start
            .zoned_date_time()
            .checked_add(SignedDuration::from_hours(2))
            .unwrap();
        assert_eq!(moment.zoned_date_time().timestamp(), expected.timestamp());
    }

    // Standard time reads later on the clock during DST.
    // Ascension of 'Abdu'l-Bahá: 1:00 standard = 2:00 on the clock.
    #[test]
    fn standard_time_during_dst() {
        // Auckland in November is on NZDT (UTC+13), one hour ahead of NZST.
        let auckland = location(-36.8485, 174.7633, jiff::tz::get!("Pacific/Auckland"));

        let commemoration = auckland
            .holy_day(BahaiHolyDay::AscensionOfAbdulBaha, 183)
            .unwrap();
        let moment = commemoration.moment().expect("StandardTime has a moment");
        // 1:00 standard = 2:00 on the clock during NZDT.
        assert_eq!(moment.time().hour(), 2);
        assert_eq!(moment.time().minute(), 0);
    }

    // Standard time without DST: the clock reads the standard time.
    #[test]
    fn standard_time_without_dst() {
        // Singapore has no DST; +08 year-round.
        let singapore = cities()
            .into_iter()
            .find(|(name, _)| *name == "Singapore")
            .unwrap()
            .1;

        // First Day of Riḍván: 15:00 standard.
        let commemoration = singapore.holy_day(BahaiHolyDay::Ridvan1st, 183).unwrap();
        let moment = commemoration.moment().expect("StandardTime has a moment");
        assert_eq!(moment.time().hour(), 15);
        assert_eq!(moment.time().minute(), 0);
    }

    // `Location::holy_day` at the range limits: errors, not panics.
    #[test]
    fn location_holy_day_at_range_limits() {
        let mumbai = cities()
            .into_iter()
            .find(|(name, _)| *name == "Mumbai")
            .unwrap()
            .1;

        // Year 0 and 1156 are outside the range.
        assert_matches!(
            mumbai.holy_day(BahaiHolyDay::NawRuz, 0),
            Err(crate::Error::DateNotSupported)
        );
        assert_matches!(
            mumbai.holy_day(BahaiHolyDay::NawRuz, 1156),
            Err(crate::Error::DateNotSupported)
        );

        // The first and last supported years work.
        assert!(mumbai.holy_day(BahaiHolyDay::NawRuz, 1).is_ok());
        assert!(mumbai.holy_day(BahaiHolyDay::NawRuz, 1155).is_ok());
    }

    // `BahaiHolyDay::commemoration()` has no moment.
    #[test]
    fn commemoration_without_location() {
        for holy_day in BahaiHolyDay::ALL {
            let c = holy_day.commemoration();
            assert_eq!(c.holy_day(), *holy_day);
            assert!(c.moment().is_none(), "{holy_day:?}");
        }
    }

    // `holy_day()` on each of the three types: `BadiDate` (no location),
    // `BadiDateTime` (no location), and `BadiMoment` (with location). One
    // Holy Day per rule branch, plus an ordinary day on each type.
    #[test]
    fn holy_day_on_all_three_types() {
        let berlin = cities()
            .into_iter()
            .find(|(name, _)| *name == "Berlin")
            .unwrap()
            .1;

        // Naw-Rúz 183 (AllDay), Ascension of Bahá'u'lláh (StandardTime 3:00),
        // Declaration of the Báb (AfterSunset 2 h), and an ordinary day.
        let naw_ruz = BadiDate::new(183, BadiMonth::Baha, 1).unwrap();
        let ascension = BahaiHolyDay::AscensionOfBahaullah.badi_date(183).unwrap();
        let declaration = BahaiHolyDay::DeclarationOfTheBab.badi_date(183).unwrap();
        let ordinary = BadiDate::new(183, BadiMonth::Baha, 2).unwrap();

        // --- BadiDate: rule is set, moment is always None ---
        let c = naw_ruz.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::NawRuz);
        assert_eq!(*c.rule(), CommemorationRule::AllDay);
        assert!(c.moment().is_none());

        let c = ascension.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::AscensionOfBahaullah);
        assert_eq!(
            *c.rule(),
            CommemorationRule::StandardTime(Time::constant(3, 0, 0, 0))
        );
        assert!(c.moment().is_none());

        let c = declaration.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::DeclarationOfTheBab);
        assert_eq!(
            *c.rule(),
            CommemorationRule::AfterSunset(SignedDuration::from_hours(2))
        );
        assert!(c.moment().is_none());

        assert!(ordinary.holy_day().is_none());

        // --- BadiDateTime: same as BadiDate, no moment ---
        let naw_ruz_dt = BadiDateTime::new(naw_ruz, Time::constant(12, 0, 0, 0));
        let c = naw_ruz_dt.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::NawRuz);
        assert!(c.moment().is_none());

        let ascension_dt = BadiDateTime::new(ascension, Time::constant(3, 0, 0, 0));
        let c = ascension_dt.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::AscensionOfBahaullah);
        assert!(c.moment().is_none());

        let declaration_dt = BadiDateTime::new(declaration, Time::constant(20, 0, 0, 0));
        let c = declaration_dt.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::DeclarationOfTheBab);
        assert!(c.moment().is_none());

        let ordinary_dt = BadiDateTime::new(ordinary, Time::constant(12, 0, 0, 0));
        assert!(ordinary_dt.holy_day().is_none());

        // --- BadiMoment: AllDay still None, StandardTime and AfterSunset have a moment ---
        let naw_ruz_m = naw_ruz.start(&berlin);
        let c = naw_ruz_m.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::NawRuz);
        assert!(c.moment().is_none(), "AllDay has no moment");

        let ascension_m = ascension.start(&berlin);
        let c = ascension_m.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::AscensionOfBahaullah);
        assert!(c.moment().is_some(), "StandardTime has a moment");

        let declaration_m = declaration.start(&berlin);
        let c = declaration_m.holy_day().unwrap();
        assert_eq!(c.holy_day(), BahaiHolyDay::DeclarationOfTheBab);
        let m = c.moment().expect("AfterSunset has a moment");
        // The moment is 2 hours after sunset.
        let expected = declaration_m
            .zoned_date_time()
            .checked_add(SignedDuration::from_hours(2))
            .unwrap();
        assert_eq!(m.zoned_date_time().timestamp(), expected.timestamp());

        let ordinary_m = ordinary.start(&berlin);
        assert!(ordinary_m.holy_day().is_none());
    }

    // The existing `is_work_suspended` still works through the new type.
    #[test]
    fn is_work_suspended_through_commemoration() {
        let naw_ruz = ending("2026-03-21");
        assert!(naw_ruz.is_work_suspended());

        let day_of_covenant = ending("2026-11-26");
        assert!(!day_of_covenant.is_work_suspended());

        let ordinary = ending("2026-03-22");
        assert!(!ordinary.is_work_suspended());
    }
}
