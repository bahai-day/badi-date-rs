//! The main city of each time zone, for
//! [`Location::approximate_from_time_zone`][crate::Location::approximate_from_time_zone]
//! ("Location and time zone" in `docs/design.md`). The files in `tzdata/` are
//! IANA's, from release 2025b (the release in chrono-tz 0.10.4), copied
//! unchanged: <https://data.iana.org/time-zones/releases/tzdata2025b.tar.gz>.

use std::{collections::HashMap, sync::LazyLock};

use chrono_tz::Tz;

use crate::{BadiDateError, Coordinates};

struct Tables {
    /// `zone.tab`: zone name to coordinates.
    zone_tab: HashMap<&'static str, Coordinates>,

    /// `zone1970.tab`, for zones `zone.tab` does not list.
    zone1970_tab: HashMap<&'static str, Coordinates>,

    /// `backward`: other name to zone name.
    links: HashMap<&'static str, &'static str>,
}

static TABLES: LazyLock<Result<Tables, BadiDateError>> =
    LazyLock::new(|| read_tables().map_err(BadiDateError::CalculationFailed));

fn read_tables() -> Result<Tables, String> {
    Ok(Tables {
        zone_tab: parse_tab(include_str!("tzdata/zone.tab"))?,
        zone1970_tab: parse_tab(include_str!("tzdata/zone1970.tab"))?,
        links: parse_links(include_str!("tzdata/backward")),
    })
}

/// Reads a `.tab` file: comment lines start with `#`; other lines are
/// tab-separated country codes, coordinates and zone name, then an optional
/// comment.
fn parse_tab(text: &'static str) -> Result<HashMap<&'static str, Coordinates>, String> {
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.split('\t').skip(1);
            match (fields.next(), fields.next()) {
                (Some(coordinates), Some(name)) => Ok((name, parse_coordinates(coordinates)?)),
                _ => Err(format!("no coordinates or name: {line}")),
            }
        })
        .collect()
}

/// Reads ISO 6709 coordinates as `zone.tab` writes them: `±DDMM±DDDMM` or
/// `±DDMMSS±DDDMMSS`.
fn parse_coordinates(text: &str) -> Result<Coordinates, String> {
    let error = || format!("bad coordinates: {text}");
    let split = text
        .char_indices()
        .skip(1)
        .find(|&(_, c)| c == '+' || c == '-')
        .map(|(index, _)| index)
        .ok_or_else(error)?;
    let (latitude, longitude) = text.split_at(split);
    let latitude = parse_angle(latitude, 2).ok_or_else(error)?;
    let longitude = parse_angle(longitude, 3).ok_or_else(error)?;
    Coordinates::new(latitude, longitude).map_err(|e| format!("{text}: {e}"))
}

/// Reads `±` and `degree_digits` digits of degrees, then minutes, then
/// optional seconds, as degrees.
fn parse_angle(text: &str, degree_digits: usize) -> Option<f64> {
    let sign = match text.get(..1)? {
        "+" => 1.0,
        "-" => -1.0,
        _ => return None,
    };
    let digits = text.get(1..)?;
    let part = |from: usize, to: usize| digits.get(from..to)?.parse::<u32>().ok();
    let degrees = part(0, degree_digits)?;
    let minutes = part(degree_digits, degree_digits + 2)?;
    let seconds = match digits.len().checked_sub(degree_digits)? {
        2 => 0,
        4 => part(degree_digits + 2, degree_digits + 4)?,
        _ => return None,
    };
    Some(sign * (f64::from(degrees) + f64::from(minutes) / 60.0 + f64::from(seconds) / 3600.0))
}

/// Reads the `Link TARGET NAME` lines.
fn parse_links(text: &'static str) -> HashMap<&'static str, &'static str> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            match (fields.next(), fields.next(), fields.next()) {
                (Some("Link"), Some(target), Some(name)) => Some((name, target)),
                _ => None,
            }
        })
        .collect()
}

/// The coordinates of the zone's main city: from `zone.tab`, or
/// `zone1970.tab` for zones `zone.tab` does not list; another name is
/// looked up as the zone it links to.
pub(crate) fn zone_coordinates(time_zone: Tz) -> Result<Coordinates, BadiDateError> {
    let tables = TABLES.as_ref().map_err(Clone::clone)?;
    let find = |name: &str| {
        tables
            .zone_tab
            .get(name)
            .or_else(|| tables.zone1970_tab.get(name))
            .copied()
    };
    let name = time_zone.name();
    find(name)
        .or_else(|| tables.links.get(name).and_then(|zone| find(zone)))
        .ok_or(BadiDateError::TimeZoneHasNoLocation(time_zone))
}

#[cfg(test)]
mod tests {
    use super::{TABLES, parse_angle, parse_tab};

    // The three files are read in full.
    #[test]
    fn tables_are_read() {
        let tables = TABLES.as_ref().unwrap();
        assert_eq!(tables.links.len(), 256);
        assert!(tables.zone_tab.len() > 400);
        assert!(tables.zone1970_tab.len() > 300);
    }

    // A line without coordinates or a name, and an angle with the wrong
    // number of digits, are errors, never a panic.
    #[test]
    fn bad_lines_are_errors() {
        assert_eq!(
            parse_tab("# comment\nXX\n").err(),
            Some("no coordinates or name: XX".to_string())
        );
        assert_eq!(parse_angle("+12345", 2), None);
    }

    #[test]
    fn angles() {
        assert_eq!(parse_angle("+3540", 2), Some(35.0 + 40.0 / 60.0));
        assert_eq!(parse_angle("-0793200", 3), Some(-(79.0 + 32.0 / 60.0)));
        assert_eq!(parse_angle("+354", 2), None);
        assert_eq!(parse_angle("3540", 2), None);
    }
}
