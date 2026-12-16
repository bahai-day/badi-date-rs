use std::fmt;

use super::util::*;
use crate::{
    BadiDateError, BadiDateLike, BadiMonth, BahaiEventsProviding, Coordinates, HolyDayProviding,
    LocalBadiDateLike, ToDateTime,
};
use chrono_tz::{OffsetName, Tz};
use serde::{Deserialize, Deserializer, Serialize};

/// A structure that holds a date in the Badí‘ (Bahá’í) calendar with associated time zone and optional coordinates
#[derive(Clone, Debug, Hash, PartialEq, Eq, Serialize)]
pub struct LocalBadiDate {
    year: u16,
    month: BadiMonth,
    day: u16,
    #[serde(skip)]
    day_of_year: u16,
    timezone: Tz,
    coordinates: Option<Coordinates>,
}

/// Deserializes through [`LocalBadiDate::new`], so the date is checked and `day_of_year` is set
impl<'de> Deserialize<'de> for LocalBadiDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Fields {
            year: u16,
            month: BadiMonth,
            day: u16,
            timezone: Tz,
            coordinates: Option<Coordinates>,
        }
        let Fields {
            year,
            month,
            day,
            timezone,
            coordinates,
        } = Fields::deserialize(deserializer)?;
        Self::new(year, month, day, timezone, coordinates).map_err(serde::de::Error::custom)
    }
}

/// Ordered by date, then time zone name, then coordinates (rounded as in
/// `PartialEq` for [`Coordinates`]), so the order agrees with `Eq`.
impl Ord for LocalBadiDate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        fn key(date: &LocalBadiDate) -> (u16, u16, &'static str, Option<(i64, i64)>) {
            let coordinates = date.coordinates.map(|c| {
                (
                    (c.latitude * 1e3).round() as i64,
                    (c.longitude * 1e3).round() as i64,
                )
            });
            (
                date.year,
                date.day_of_year,
                date.timezone.name(),
                coordinates,
            )
        }
        key(self).cmp(&key(other))
    }
}

impl PartialOrd for LocalBadiDate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for LocalBadiDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let zone = match self.start() {
            Ok(start) => start
                .offset()
                .abbreviation()
                .map(String::from)
                .unwrap_or_else(|| start.offset().to_string()),
            Err(_) => self.timezone.name().to_string(),
        };
        write!(
            f,
            "{:0>3}-{:0>2}-{:0>2} {}{}",
            self.year,
            match self.month {
                BadiMonth::Month(month) => month,
                BadiMonth::AyyamIHa => 0,
            },
            self.day,
            match self.coordinates {
                Some(coords) => format!("{} ", coords),
                None => String::default(),
            },
            zone,
        )
    }
}

impl LocalBadiDate {
    /// Create a new [`LocalBadiDate`] given day, [`BadiMonth`], year,
    /// with optionals [`Coordinates`], [`chrono_tz::Tz`]; checks for validity
    pub fn new(
        year: u16,
        month: BadiMonth,
        day: u16,
        timezone: Tz,
        coordinates: Option<Coordinates>,
    ) -> Result<Self, BadiDateError> {
        validate(year, month, day)?;
        let day_of_year = day_of_year(year, &month, day)?;
        Ok(Self {
            year,
            month,
            day,
            coordinates,
            timezone,
            day_of_year,
        })
    }
}

impl BadiDateLike for LocalBadiDate {
    fn year(&self) -> u16 {
        self.year
    }

    fn month(&self) -> BadiMonth {
        self.month
    }

    fn day(&self) -> u16 {
        self.day
    }

    fn day_of_year(&self) -> u16 {
        self.day_of_year
    }

    fn with_day(&self, day: u16) -> Result<LocalBadiDate, BadiDateError> {
        Self::new(self.year, self.month, day, self.timezone, self.coordinates)
    }

    fn with_ymd(
        &self,
        year: u16,
        month: BadiMonth,
        day: u16,
    ) -> Result<LocalBadiDate, BadiDateError> {
        Self::new(year, month, day, self.timezone, self.coordinates)
    }

    fn with_month(&self, month: BadiMonth) -> Result<LocalBadiDate, BadiDateError> {
        Self::new(self.year, month, self.day, self.timezone, self.coordinates)
    }

    fn with_year(&self, year: u16) -> Result<LocalBadiDate, BadiDateError> {
        Self::new(year, self.month, self.day, self.timezone, self.coordinates)
    }

    fn with_year_and_doy(&self, year: u16, day_of_year: u16) -> Result<Self, BadiDateError> {
        let (month, day) = month_and_day_from_doy(year, day_of_year)?;
        Self::new(year, month, day, self.timezone, self.coordinates)
    }
}

impl LocalBadiDateLike for LocalBadiDate {
    fn timezone(&self) -> Tz {
        self.timezone
    }

    fn coordinates(&self) -> Option<Coordinates> {
        self.coordinates
    }
}

impl HolyDayProviding for LocalBadiDate {}

impl BahaiEventsProviding for LocalBadiDate {}
