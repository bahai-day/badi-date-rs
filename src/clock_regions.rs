//! Regions where the Badí‘ day begins at a clock time instead of sunset,
//! and the times, as badiDate gives them ("When a day begins" in
//! `docs/design.md`). The regions' shapes are built from national boundary
//! data by `tools/clock-regions` into `clock_regions.bin`; the times follow
//! badiDate's `localBadiDate.ts`.

use std::sync::LazyLock;

use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta};
use chrono_tz::{OffsetComponents, Tz};
use strum::VariantArray;

use crate::{BadiDateError, BadiDateLike, BadiMonth, Coordinates, Location, NaiveBadiDate};

#[cfg(test)]
mod tests;

/// Start of the day (local time) where the day begins at a clock time.
pub(crate) const START_OF_DAY_FALLBACK: NaiveTime =
    NaiveTime::from_hms_opt(18, 0, 0).expect("18:00:00 is a valid clock time");

/// Sunrise (local time) where the day begins at a clock time.
pub(crate) const SUNRISE_FALLBACK: NaiveTime =
    NaiveTime::from_hms_opt(6, 0, 0).expect("06:00:00 is a valid clock time");

/// Beyond this latitude, north or south, and outside the clock regions,
/// the day begins at 18:00 ("Clock times in the far north and south" in
/// `docs/design.md`).
pub(crate) const CLOCK_LATITUDE: f64 = 60.0;

/// A region whose National Spiritual Assembly sets when the Badí‘ day
/// begins differently from the crate's fallback: 18:00 beyond 60° north or
/// south, sunset closer to the equator. Each region is the territory as
/// the civil government that defines it by law sets it, simplified only to
/// keep the crate small, at sea; each variant names its sources. More
/// regions may be added.
///
/// The shapes are lossy, simplified copies of the official ones, made only
/// for this crate. For the shapes themselves, use the cited sources. The
/// tool that downloads the sources and builds the shapes, and its method,
/// are published so anyone can rebuild them or report an error:
/// <https://github.com/bahai-day/badi-date-rs/tree/main/tools/clock-regions>.
///
/// ```
/// use badi_date::ClockRegion;
///
/// assert!(ClockRegion::ALL.contains(&ClockRegion::UnitedKingdom));
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, VariantArray)]
#[non_exhaustive]
pub enum ClockRegion {
    /// Canada at and north of 60°: the day begins at 18:00, sunrise 06:30.
    ///
    /// - Rule: the National Spiritual Assembly of Canada, after the
    ///   Spiritual Assembly of Whitehorse asked: "the National Spiritual
    ///   Assembly has decided that the hours for sunrise and sunset will be
    ///   0630h and 1800h respectively. As there are only a few days each
    ///   year that do not have great inequalities in the hours of daylight
    ///   and darkness, these hours will apply year-round at and north of 60
    ///   degrees latitude", *Bahá’í Canada* 12:9, January 2000,
    ///   <https://bahai.works/Bahá’í_Canada/Volume_12/Issue_9>; again in
    ///   12:10, February 2000, and 22:5, 2010: "the National Spiritual
    ///   Assembly has set the hours for sunrise and sunset for the purposes
    ///   of both prayer and fasting at 0630h and 1800h respectively. These
    ///   hours apply year-round at and north of 60 degrees latitude",
    ///   <https://bahai.works/Bahá’í_Canada/Volume_22/Issue_5/Text>. South
    ///   of 60°, sunset: "The Bahá’í day ends and a new one begins at
    ///   sunset", <https://www.bahai.ca/en/holy-days/>.
    /// - Data: Natural Resources Canada, CanVec 1:1M, Administrative,
    ///   <https://ftp.maps.canada.ca/pub/nrcan_rncan/vector/canvec/shp/Admin/canvec_1M_CA_Admin_shp.zip>,
    ///   downloaded 19 December 2026; Canada's land with its territorial
    ///   sea: "the line every point of
    ///   which is at a distance of 12 nautical miles from the nearest point
    ///   of the baselines" (Oceans Act, section 4),
    ///   <https://laws-lois.justice.gc.ca/eng/acts/o-2.4/page-1.html>.
    ///   In the Beaufort Sea it stops at Canada's line, the 141st meridian;
    ///   Canada and the United States have not agreed on their sea boundary
    ///   there (joint statement, 24 September 2024,
    ///   <https://www.canada.ca/en/global-affairs/news/2024/09/joint-statement-on-creation-of-joint-task-force-to-negotiate-beaufort-sea-boundary.html>).
    ///   Contains information licensed under the Open Government Licence –
    ///   Canada.
    Canada,

    /// Finland: the day begins at 18:00 standard time (19:00 during
    /// daylight saving), sunrise 06:00 (07:00); the real sun during ‘Alá.
    ///
    /// - Rule: the National Spiritual Assembly of the Bahá’ís of Finland,
    ///   6 September 2024: "kellon mukaan koko Suomessa" (by the clock in all
    ///   of Finland); "Talviaikana vuorokausi vaihtuu klo 18.00. Kesäaikana
    ///   vuorokausi vaihtuu klo 19.00" (in winter time the day changes at
    ///   18:00, in summer time at 19:00); the morning "talviaikana aamulla
    ///   klo 6.00–12.00 … kesäaikana aamulla klo 7.00–13.00" (in winter time
    ///   06:00–12:00, in summer time 07:00–13:00), and during ‘Alá "aamulla
    ///   auringonnoususta" (in the morning from sunrise),
    ///   <https://www.bahai.fi/ohjeita/2024-9-6-velvollisuusrukousten-ja-paaston-noudattaminen-sek-juhlien-ja-pyhpivien-viettoajat>.
    /// - Data: National Land Survey of Finland (Maanmittauslaitos),
    ///   municipal division 2026 (Kuntajako), layer `Valtakunta`, 1:10,000,
    ///   <https://kartat.kapsi.fi/files/kuntajako/kuntajako_10k/etrs89/gpkg/TietoaKuntajaosta_2026_10k.zip>;
    ///   to the territorial-sea line; downloaded 19 December 2026. Contains
    ///   data from the National Land Survey of Finland, Kuntajako 1:10 000,
    ///   2026 edition, CC BY 4.0.
    Finland,

    /// Norway south of 60.1° N: the day begins at 18:00, sunrise 06:00.
    /// Further north the fallback gives the same.
    ///
    /// - Rule: the National Spiritual Assembly of Norway to all Bahá’ís in
    ///   Norway, 26 March 2021, after asking the Universal House of Justice
    ///   about "sommertid på klokkeslett som er brukt i Norge ifm. bønn,
    ///   faste og bahá’í-døgnet" (summer time and the clock times used in
    ///   Norway for prayer, the Fast and the Bahá’í day): morning
    ///   06:00–12:00 (summer time 06:00–13:00), noon 12:00–18:00
    ///   (13:00–18:00), evening 18:00–20:00; "Starten på bahá’í-døgnet
    ///   forblir uforandret" (the start of the Bahá’í day remains
    ///   unchanged), <https://bibliotek.bahai.no/s/Sommertid-og-tider-for-obligatorisk-bnn.pdf>.
    ///   The national publisher's school book (Bahá’í Forlag, 2020): "Ny dag
    ///   begynner ved solnedgang eller kl. 18 kvelden før" (a new day begins
    ///   at sunset or at 18:00 the evening before); the Fast "fra
    ///   soloppgang til solnedgang, eller fra kl. 06:00 til kl. 18:00",
    ///   <https://bibliotek.bahai.no/s/Bahai-Skolebok-nett.pdf>. From July
    ///   2007 to July 2020 the North Calotte (Finnmark, Troms and northern
    ///   Nordland) was under the National Spiritual Assembly of Finland
    ///   (*Bahá’í-nytt*, November 2020,
    ///   <https://www.bahai.no/s/Bahai-Nytt-202011-BE177-nr-02.pdf>).
    /// - Data: Kartverket, Administrative enheter kommuner
    ///   (municipalities), Geonorge dataset
    ///   `041f1e6e-bdbc-4091-b48f-8a5990f3cc5b`, ordered through
    ///   <https://nedlasting.geonorge.no/api/order>, downloaded 19 December
    ///   2026; to the territorial-sea line. © Kartverket, CC BY 4.0.
    Norway,

    /// Shetland, in the United Kingdom, north of 59.9° N: the real sunset
    /// and sunrise, also beyond 60°.
    ///
    /// - Rule: the National Spiritual Assembly of the Bahá’ís of the United
    ///   Kingdom gives the Holy Days and the Fast by sunset, with no
    ///   exception for the north: "Commemorated at about two hours after
    ///   sunset on 23 May"; the Fast "between sunrise and sunset",
    ///   <https://www.bahai.org.uk/calendar>.
    /// - Boundary: Shetland Islands is a council area of Scotland (Local
    ///   Government etc. (Scotland) Act 1994, Schedule 1), whose
    ///   "boundaries … shall be mered by Ordnance Survey" (Part II),
    ///   <https://www.legislation.gov.uk/ukpga/1994/39/schedule/1>. The
    ///   territorial sea: "the breadth of the territorial sea adjacent to
    ///   the United Kingdom shall for all purposes be 12 nautical miles"
    ///   (Territorial Sea Act 1987, section 1),
    ///   <https://www.legislation.gov.uk/ukpga/1987/49/section/1>.
    /// - Data: Ordnance Survey, Boundary-Line, INSPIRE administrative units,
    ///   <https://api.os.uk/downloads/v1/products/BoundaryLine>, downloaded
    ///   22 December 2026, whose outer
    ///   line is "the extent of the realm (EOR) … digitised on the alignment
    ///   of the mean low water (springs)",
    ///   <https://docs.os.uk/os-downloads/products/areas-and-zones-portfolio/boundary-line/boundary-line-product-information/the-coastline-and-associated-items>;
    ///   Shetland's land with 12 nautical miles of sea. © Crown copyright
    ///   and database rights, Ordnance Survey.
    UnitedKingdom,
}

impl ClockRegion {
    /// Every region.
    pub const ALL: &'static [ClockRegion] = <Self as VariantArray>::VARIANTS;
}

/// The westernmost, southernmost, easternmost and northernmost longitude
/// and latitude of some points.
#[derive(Clone, Copy, Debug)]
struct Bounds([f64; 4]);

impl Bounds {
    fn of<'a>(points: impl IntoIterator<Item = &'a [f64; 2]>) -> Self {
        let mut bounds = [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ];
        for &[x, y] in points {
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x),
                bounds[3].max(y),
            ];
        }
        Self(bounds)
    }

    fn contains(&self, longitude: f64, latitude: f64) -> bool {
        let [west, south, east, north] = self.0;
        (west..=east).contains(&longitude) && (south..=north).contains(&latitude)
    }
}

/// A polygon's points, as [longitude, latitude], and its bounds.
struct Polygon {
    points: Vec<[f64; 2]>,
    bounds: Bounds,
}

/// A region, its polygons and the bounds of all of them.
struct Region {
    region: ClockRegion,
    polygons: Vec<Polygon>,
    bounds: Bounds,
}

static REGIONS: LazyLock<Vec<Region>> = LazyLock::new(|| {
    unpack(include_bytes!("clock_regions.bin")).expect("embedded clock regions must be valid")
});

/// Reads `clock_regions.bin`, as `pack` in `tools/clock-regions/src/pack.rs`
/// writes it: for each region, its name's length and name, its number of
/// polygons, and each polygon as its number of points and each point as the
/// step from the one before (from 0, 0) in longitude and latitude, in
/// 1/100,000 of a degree. Numbers are zigzag varints.
fn unpack(bytes: &[u8]) -> Result<Vec<Region>, String> {
    let mut reader = Reader { bytes, at: 0 };
    let mut regions = Vec::new();
    while reader.at < bytes.len() {
        let length = usize::from(reader.byte()?);
        let region = match reader.take(length)? {
            b"Canada" => ClockRegion::Canada,
            b"Finland" => ClockRegion::Finland,
            b"Norway" => ClockRegion::Norway,
            b"United Kingdom" => ClockRegion::UnitedKingdom,
            name => return Err(format!("unknown region {}", String::from_utf8_lossy(name))),
        };
        let mut polygons = Vec::new();
        for _ in 0..reader.count()? {
            let (mut x, mut y) = (0_i64, 0_i64);
            let mut points = Vec::new();
            for _ in 0..reader.count()? {
                x += reader.varint()?;
                y += reader.varint()?;
                points.push([x as f64 / 1e5, y as f64 / 1e5]);
            }
            let bounds = Bounds::of(&points);
            polygons.push(Polygon { points, bounds });
        }
        let bounds = Bounds::of(polygons.iter().flat_map(|polygon| &polygon.points));
        regions.push(Region {
            region,
            polygons,
            bounds,
        });
    }
    Ok(regions)
}

/// Reads `clock_regions.bin` from the start.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, String> {
        let byte = *self.bytes.get(self.at).ok_or("the regions end too soon")?;
        self.at += 1;
        Ok(byte)
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8], String> {
        let taken = self
            .bytes
            .get(self.at..self.at + length)
            .ok_or("the regions end too soon")?;
        self.at += length;
        Ok(taken)
    }

    /// A zigzag varint: 7 bits a byte, low bits first.
    fn varint(&mut self) -> Result<i64, String> {
        let mut value: u64 = 0;
        for shift in (0..64).step_by(7) {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7F) << shift;
            if byte < 0x80 {
                return Ok((value >> 1) as i64 ^ -((value & 1) as i64));
            }
        }
        Err("a number in the regions is too long".to_string())
    }

    fn count(&mut self) -> Result<i64, String> {
        let count = self.varint()?;
        if count < 0 {
            return Err(format!("a count of {count} in the regions"));
        }
        Ok(count)
    }
}

/// Whether the point is inside the polygon, by the even-odd rule.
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

impl ClockRegion {
    /// The region the coordinates are in, if any. The regions do not overlap.
    pub(crate) fn at(coordinates: Coordinates) -> Option<Self> {
        let latitude = coordinates.latitude();
        let longitude = coordinates.longitude();
        REGIONS
            .iter()
            .filter(|region| region.bounds.contains(longitude, latitude))
            .find(|region| {
                region.polygons.iter().any(|polygon| {
                    polygon.bounds.contains(longitude, latitude)
                        && inside(longitude, latitude, &polygon.points)
                })
            })
            .map(|region| region.region)
    }

    /// Whether the region keeps a clock time in the evening of `date`. The
    /// United Kingdom never does. In Finland, every sunset that begins or
    /// ends a day of ‘Alá is the real one: the evenings that end the last
    /// day of Ayyám-i-Há and each day of ‘Alá.
    pub(crate) fn uses_clock(self, date: NaiveDate) -> bool {
        match self {
            ClockRegion::UnitedKingdom => return false,
            ClockRegion::Finland => {}
            ClockRegion::Canada | ClockRegion::Norway => return true,
        }
        let Ok(ending) = NaiveBadiDate::try_from(date) else {
            return true;
        };
        let last_of_ayyamiha = ending.month() == BadiMonth::AyyamIHa
            && BadiMonth::AyyamIHa
                .number_of_days(ending.year())
                .expect("a valid Badí‘ date must have a valid Ayyám-i-Há length")
                == ending.day();
        !(ending.month() == BadiMonth::Ala || last_of_ayyamiha)
    }

    /// The clock time at which the day changes in the evening of `date`:
    /// 18:00; in Finland 18:00 standard time, so 19:00 during daylight
    /// saving.
    pub(crate) fn day_change(
        self,
        location: Location,
        date: NaiveDate,
    ) -> Result<DateTime<Tz>, BadiDateError> {
        self.at_time(location, date, START_OF_DAY_FALLBACK)
    }

    /// The sunrise during `date`, which ends in the evening of `ending_on`,
    /// by the national rules: 06:00; in Canada 06:30; in Finland 06:00
    /// standard time, so 07:00 during daylight saving. `None` in the United
    /// Kingdom, and in Finland during ‘Alá, where the sunrise is the real
    /// one.
    pub(crate) fn sunrise(
        self,
        location: Location,
        date: &NaiveBadiDate,
        ending_on: NaiveDate,
    ) -> Result<Option<DateTime<Tz>>, BadiDateError> {
        let time = match self {
            ClockRegion::UnitedKingdom => return Ok(None),
            ClockRegion::Finland if date.month() == BadiMonth::Ala => return Ok(None),
            ClockRegion::Canada => SUNRISE_FALLBACK + TimeDelta::minutes(30),
            _ => SUNRISE_FALLBACK,
        };
        self.at_time(location, ending_on, time).map(Some)
    }

    /// `time` on `date` on the region's clock; in Finland in standard time,
    /// so an hour later during daylight saving.
    fn at_time(
        self,
        location: Location,
        date: NaiveDate,
        time: NaiveTime,
    ) -> Result<DateTime<Tz>, BadiDateError> {
        let moment = location.on_clock(date, time);
        if self == ClockRegion::Finland && moment.offset().dst_offset() != TimeDelta::zero() {
            return moment
                .checked_add_signed(TimeDelta::hours(1))
                .ok_or(BadiDateError::DateNotSupported);
        }
        Ok(moment)
    }
}
