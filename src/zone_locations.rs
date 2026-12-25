//! The main city of each time zone, for
//! [`Location::approximate_from_time_zone`][crate::Location::approximate_from_time_zone]
//! ("Location and time zone" in `docs/design.md`). The files in `tzdata/` are
//! IANA's, from release 2025b, copied unchanged:
//! <https://data.iana.org/time-zones/releases/tzdata2025b.tar.gz>.
//!
//! Release 2026f has the same cities at the same coordinates, but its
//! `backward` no longer links `EST5EDT`, `CST6CDT`, `MST7MDT` and `PST8PDT`
//! to their cities
//! (<https://data.iana.org/time-zones/releases/tzdata2026f.tar.gz>, retrieved
//! 2026-12-24).

use std::{collections::HashMap, sync::LazyLock};

use jiff::tz::TimeZone;

use crate::{BadiDateError, Coordinates};

struct Tables {
    /// `zone.tab`: zone name to coordinates.
    zone_tab: HashMap<&'static str, Coordinates>,

    /// `zone1970.tab`, for zones `zone.tab` does not list.
    zone1970_tab: HashMap<&'static str, Coordinates>,

    /// `backward`: other name to zone name.
    links: HashMap<&'static str, &'static str>,
}

static TABLES: LazyLock<Tables> =
    LazyLock::new(|| read_tables().expect("embedded time-zone tables must be valid"));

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
    if minutes >= 60 || seconds >= 60 {
        return None;
    }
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
pub(crate) fn zone_coordinates(time_zone: &TimeZone) -> Result<Coordinates, BadiDateError> {
    let tables = &*TABLES;
    let find = |name: &str| {
        tables
            .zone_tab
            .get(name)
            .or_else(|| tables.zone1970_tab.get(name))
            .copied()
    };
    let name = time_zone
        .iana_name()
        .ok_or_else(|| BadiDateError::TimeZoneHasNoLocation(format!("{time_zone:?}")))?;
    find(name)
        .or_else(|| tables.links.get(name).and_then(|zone| find(zone)))
        .ok_or_else(|| BadiDateError::TimeZoneHasNoLocation(name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{TABLES, parse_angle, parse_coordinates, parse_tab};

    // The three files are read in full.
    #[test]
    fn tables_are_read() {
        let tables = &*TABLES;
        assert_eq!(tables.links.len(), 256);
        assert!(tables.zone_tab.len() > 400);
        assert!(tables.zone1970_tab.len() > 300);
    }

    // A line without coordinates or a name is an error, never a panic.
    #[test]
    fn bad_lines_are_errors() {
        for line in ["XX", "XX\t+3539+13946"] {
            assert_eq!(
                parse_tab(line).err(),
                Some(format!("no coordinates or name: {line}"))
            );
        }
        assert_eq!(
            parse_tab("XX\t+3539\tZone/Name").err(),
            Some("bad coordinates: +3539".to_string())
        );
    }

    // ISO 6709 coordinates have a latitude and longitude sign, two digits
    // of minutes, and optionally two of seconds; minutes and seconds are
    // 00–59. Malformed digits, UTF-8 at a field boundary, and coordinates
    // outside WGS-84 are errors, never panics or silently changed values.
    #[test]
    fn bad_coordinates_are_errors() {
        for text in [
            "",
            "+3539",
            "+35+13946",
            "+3539+139",
            "+35a9+13946",
            "+3539a9+1394600",
            "+3539+1394x",
            "+35é0+13946",
            "+3560+00000",
            "+350060+0000000",
            "+0000+00060",
            "+000000+0000060",
        ] {
            assert_eq!(
                parse_coordinates(text).err(),
                Some(format!("bad coordinates: {text}")),
                "{text}"
            );
        }
        assert_eq!(
            parse_coordinates("+9100+00000").err(),
            Some("+9100+00000: latitude must be from -90 to 90".to_string())
        );
        assert_eq!(
            parse_coordinates("+0000+18100").err(),
            Some("+0000+18100: longitude must be from -180 to 180".to_string())
        );
    }

    #[test]
    fn angles() {
        assert_eq!(parse_angle("+3540", 2), Some(35.0 + 40.0 / 60.0));
        assert_eq!(parse_angle("-0793200", 3), Some(-(79.0 + 32.0 / 60.0)));
        assert_eq!(
            parse_angle("+355959", 2),
            Some(35.0 + 59.0 / 60.0 + 59.0 / 3600.0)
        );
        for text in [
            "", "+", "+354", "3540", "+12345", "+35a0", "+3539a9", "+35é0", "+3560", "+350060",
        ] {
            assert_eq!(parse_angle(text, 2), None, "{text}");
        }
    }
}
