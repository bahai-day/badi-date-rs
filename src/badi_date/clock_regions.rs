//! Regions where the Badí‘ day begins at a clock time instead of sunset,
//! and the times, ported from badiDate ("When a day begins" in
//! `docs/design.md`). The polygons are badiDate's, unchanged, in
//! `clock_regions.txt`; the checks below follow its `clockLocations.ts` and
//! `localBadiDate.ts` step by step, so the answers match.

use std::sync::LazyLock;

use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta};
use chrono_tz::{OffsetComponents, Tz};

use crate::{
    BadiDateError, BadiDateLike, BadiMonth, Coordinates, NaiveBadiDate,
    badi_date::util::local_datetime,
    statics::{START_OF_DAY_FALLBACK, SUNRISE_FALLBACK},
};

/// A region with its own clock time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ClockRegion {
    Canada,
    Finland,
    Iceland,
    Norway,
    Sweden,
    Usa,
}

/// A polygon's points, as [longitude, latitude].
type Polygon = Vec<[f64; 2]>;

type Regions = Vec<(ClockRegion, Vec<Polygon>)>;

static REGIONS: LazyLock<Result<Regions, String>> =
    LazyLock::new(|| parse(include_str!("clock_regions.txt")));

/// Reads `clock_regions.txt`: comment lines start with `#`; each other line
/// is `Name: [polygons],`.
fn parse(text: &str) -> Result<Regions, String> {
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let (name, polygons) = line.split_once(": ").ok_or(format!("no name: {line}"))?;
            let region = match name {
                "Canada" => ClockRegion::Canada,
                "Finland" => ClockRegion::Finland,
                "Iceland" => ClockRegion::Iceland,
                "Norway" => ClockRegion::Norway,
                "Sweden" => ClockRegion::Sweden,
                "USA" => ClockRegion::Usa,
                _ => return Err(format!("unknown region {name}")),
            };
            let polygons = serde_json::from_str(polygons.trim_end().trim_end_matches(','))
                .map_err(|error| format!("{name}: {error}"))?;
            Ok((region, polygons))
        })
        .collect()
}

/// Whether the point is inside the polygon, by badiDate's `pointInPolygon`.
fn inside(longitude: f64, latitude: f64, polygon: &[[f64; 2]]) -> bool {
    let (x, y) = (longitude, latitude);
    let mut inside = false;
    let mut j = polygon.len().wrapping_sub(1);
    for (i, &[xi, yi]) in polygon.iter().enumerate() {
        if let Some(&[xj, yj]) = polygon.get(j)
            && (yi < y) != (yj < y)
            && (xi <= x || xj <= x)
            && xi + (y - yi) * (xj - xi) / (yj - yi) < x
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// The region the coordinates are in, if any: badiDate's
/// `clockLocationFromPolygons`, with its quick exclusions and its order.
pub(crate) fn clock_region(
    coordinates: &Coordinates,
) -> Result<Option<ClockRegion>, BadiDateError> {
    let Coordinates {
        latitude,
        longitude,
    } = *coordinates;
    if latitude < 51.0 || (latitude < 57.0 && longitude > -129.0 && longitude < 172.0) {
        return Ok(None);
    }
    let regions = REGIONS
        .as_ref()
        .map_err(|error| BadiDateError::CalculationFailed(error.clone()))?;
    let candidates = [
        (ClockRegion::Usa, !(-129.9..=172.4).contains(&longitude)),
        (ClockRegion::Canada, longitude > -141.1 && longitude < -61.1),
        (ClockRegion::Iceland, longitude > -25.0 && longitude < -12.8),
        (ClockRegion::Norway, longitude > -9.2 && longitude < 33.6),
        (ClockRegion::Sweden, longitude > 10.9 && longitude < 24.2),
        (ClockRegion::Finland, longitude > 19.1 && longitude < 31.6),
    ];
    for (candidate, plausible) in candidates {
        if !plausible {
            continue;
        }
        let found = regions
            .iter()
            .filter(|(region, _)| *region == candidate)
            .flat_map(|(_, polygons)| polygons)
            .any(|polygon| inside(longitude, latitude, polygon));
        if found {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

/// Whether the region keeps a clock time in the evening of `date`. In
/// Finland, every sunset that begins or ends a day of ‘Alá is the real one:
/// the evenings that end the last day of Ayyám-i-Há and each day of ‘Alá.
pub(crate) fn uses_clock(region: ClockRegion, date: NaiveDate) -> bool {
    if region != ClockRegion::Finland {
        return true;
    }
    let Ok(ending) = NaiveBadiDate::try_from(date) else {
        return true;
    };
    let last_of_ayyamiha = ending.month() == BadiMonth::AyyamIHa
        && BadiMonth::AyyamIHa.number_of_days(ending.year()).ok() == Some(ending.day());
    !(ending.month() == BadiMonth::Month(19) || last_of_ayyamiha)
}

/// The clock time the day begins in the evening of `date`: 18:00; in
/// Alaska and Finland 18:00 standard time, so 19:00 during daylight saving.
pub(crate) fn clock_time(
    region: ClockRegion,
    tz: Tz,
    date: NaiveDate,
) -> Result<DateTime<Tz>, BadiDateError> {
    region_time(region, tz, date, START_OF_DAY_FALLBACK)
}

/// The sunrise during `date`, which ends in the evening of `ending_on`, by
/// badiDate's `localBadiDate.ts`: 06:00; in Canada 06:30; in Alaska and
/// Finland 06:00 standard time, so 07:00 during daylight saving. `None` in
/// Finland during ‘Alá, where the sunrise is the real one.
pub(crate) fn clock_sunrise(
    region: ClockRegion,
    tz: Tz,
    date: &NaiveBadiDate,
    ending_on: NaiveDate,
) -> Result<Option<DateTime<Tz>>, BadiDateError> {
    let time = match region {
        ClockRegion::Finland if date.month() == BadiMonth::Month(19) => return Ok(None),
        ClockRegion::Canada => SUNRISE_FALLBACK + TimeDelta::minutes(30),
        _ => SUNRISE_FALLBACK,
    };
    region_time(region, tz, ending_on, time).map(Some)
}

/// `time` on `date` on the region's clock; in Alaska and Finland in
/// standard time, so an hour later during daylight saving.
fn region_time(
    region: ClockRegion,
    tz: Tz,
    date: NaiveDate,
    time: NaiveTime,
) -> Result<DateTime<Tz>, BadiDateError> {
    let moment = local_datetime(tz, date, time);
    let standard_time = matches!(region, ClockRegion::Usa | ClockRegion::Finland);
    if standard_time && moment.offset().dst_offset() != TimeDelta::zero() {
        return moment
            .checked_add_signed(TimeDelta::hours(1))
            .ok_or(BadiDateError::DateNotSupported);
    }
    Ok(moment)
}

#[cfg(test)]
mod tests {
    use super::{ClockRegion, REGIONS};

    // All six regions are read from the copied file.
    #[test]
    fn regions_are_read() {
        let regions = REGIONS.as_ref().unwrap();
        let names: Vec<ClockRegion> = regions.iter().map(|(region, _)| *region).collect();
        assert_eq!(
            names,
            [
                ClockRegion::Canada,
                ClockRegion::Finland,
                ClockRegion::Iceland,
                ClockRegion::Norway,
                ClockRegion::Sweden,
                ClockRegion::Usa
            ]
        );
        assert!(regions.iter().all(|(_, polygons)| !polygons.is_empty()));
    }
}
