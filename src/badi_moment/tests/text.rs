//! A moment as text, written by `Display` and read by `FromStr`.

use std::assert_matches;

use jiff::{
    SignedDuration, Timestamp, ToSpan,
    tz::{self, Offset, TimeZone},
};

use crate::{
    BadiDateTime, BadiMoment, Error, LocalMoments, Location,
    test_support::{cases, date_numbered as month, day_at, location, moment, world},
};

/// 1 Qawl 184, 19:00 in Lima: the evening of 22 November 2027.
const LIMA: &str = "184-14-01T19:00:00-05:00[America/Lima](12.0464S,77.0428W)";

fn lima() -> Location {
    location(-12.0464, -77.0428, tz::get!("America/Lima"))
}

fn stockholm() -> Location {
    location(59.3293, 18.0686, tz::get!("Europe/Stockholm"))
}

/// Reads `text` and checks that it is `expected`, at the same location, and
/// is written the same way again.
#[track_caller]
fn assert_reads(text: &str, expected: &BadiMoment) {
    let read: BadiMoment = text
        .parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"));
    assert_eq!(read, *expected, "{text}");
    assert_eq!(read.badi_date(), expected.badi_date(), "{text}");
    assert_eq!(read.location(), expected.location(), "{text}");
    assert_eq!(read.start(), expected.start(), "{text}");
    assert_eq!(read.to_string(), text);
}

// The date, clock time, offset, time zone and coordinates, with `~` before
// coordinates that are approximate. Each hemisphere has its letter, and
// coordinates have no more decimals than they need.
#[test]
fn written_and_read() {
    let fixed = |seconds| TimeZone::fixed(Offset::from_seconds(seconds).unwrap());
    for (at, place, text) in [
        ("2027-11-22T19:00:00-05:00", lima(), LIMA),
        (
            "2027-11-22T19:00:00-05:00",
            lima().approximate(),
            "184-14-01T19:00:00-05:00[America/Lima]~(12.0464S,77.0428W)",
        ),
        (
            "2027-03-21T12:00:00Z",
            location(-1.2921, 36.8219, tz::get!("Africa/Nairobi")),
            "184-01-01T15:00:00+03:00[Africa/Nairobi](1.2921S,36.8219E)",
        ),
        (
            "2027-02-26T12:00:00+05:30",
            location(28.6139, 77.209, tz::get!("Asia/Kolkata")),
            "183-00-01T12:00:00+05:30[Asia/Kolkata](28.6139N,77.209E)",
        ),
        (
            "2027-03-21T12:34:56.123456789Z",
            location(19.4326, -99.1332, fixed(-23_796)),
            "184-01-01T05:58:20.123456789-06:36:36[-06:36:36](19.4326N,99.1332W)",
        ),
        (
            "2027-03-21T12:00:00Z",
            location(0.0, 0.0, fixed(3_600)),
            "184-01-01T13:00:00+01:00[+01:00](0N,0E)",
        ),
        (
            "2027-03-21T12:00:00Z",
            location(0.00001, -0.00001, fixed(3_600)),
            "184-01-01T13:00:00+01:00[+01:00](0.00001N,0.00001W)",
        ),
    ] {
        let expected = BadiMoment::at(moment(at), &place).unwrap();
        assert_eq!(expected.to_string(), text);
        assert_reads(text, &expected);
    }
}

// Around the world, from 1 BE, when most clocks kept local mean time, to the
// last year: the start of a day, its middle, and its last nanosecond.
#[test]
fn read_back_around_the_world() {
    for (_, place) in world() {
        for date in [
            month(1, 4, 8),
            month(183, 3, 1),
            month(184, 1, 1),
            month(184, 10, 16),
            month(1155, 19, 1),
        ] {
            let start = date.start(&place);
            let end = Timestamp::from(date.end(&place).unwrap());
            let middle = Timestamp::from(start.clone()) + start.day_duration() / 2;
            for at in [
                Timestamp::from(start.clone()),
                middle,
                end - SignedDuration::from_nanos(1),
            ] {
                let expected = BadiMoment::at(at, &place).unwrap();
                assert_eq!(expected.badi_date(), date);
                assert_reads(&expected.to_string(), &expected);
            }
        }
    }
}

// Every half hour of the days when clocks changed, skipped a whole day or
// repeated one, with the first and last nanosecond. A skipped day has none:
// its date begins and ends at the same moment.
#[test]
fn read_back_on_days_the_clock_changed() {
    for (_, place, day) in cases() {
        let (date, start, end) = day_at(&place, day);
        let half_hours = start
            .series(30.minutes())
            .take_while(|at| *at < end)
            .chain([end - SignedDuration::from_nanos(1)])
            .filter(|at| start <= *at);
        for at in half_hours {
            let expected = BadiMoment::at(at, &place).unwrap();
            assert_eq!(expected.badi_date(), date);
            assert_reads(&expected.to_string(), &expected);
        }
    }
}

// In spring the Sun sets later each day, so the clock time at which a day
// begins comes again 24 hours later, before the day ends, at the same
// offset. `[2]` tells the two apart.
#[test]
fn the_same_clock_time_again_before_sunset() {
    let start = month(184, 1, 1).start(&stockholm());
    let first = start.to_string();
    assert!(!first.contains("]["), "{first}");
    assert_reads(&first, &start);

    let again = Timestamp::from(start.clone()) + SignedDuration::from_hours(24);
    let again = BadiMoment::at(again, &stockholm()).unwrap();
    assert_eq!(again.badi_date(), start.badi_date());
    assert_eq!(again.time(), start.time());
    let second = first.replace("[Europe/Stockholm]", "[Europe/Stockholm][2]");
    assert_eq!(again.to_string(), second);
    assert_reads(&second, &again);
}

/// 17:44:22.132686137 on 12 Raḥmat 49 in Apia at `offset`, with `marks`
/// between the time zone and the coordinates.
fn apia_text(offset: &str, marks: &str) -> String {
    format!("049-06-12T17:44:22.132686137{offset}[Pacific/Apia]{marks}(13.8333S,171.7667W)")
}

// Samoa repeated 4 July 1892, so this clock time comes three times on one
// date: once at the offset before the change, and twice at the one after it,
// 24 hours less (Python's `zoneinfo` gives the same offsets). The moments in
// UTC are those in `a_repeated_civil_day_preserves_all_three_moments`.
#[test]
fn the_same_clock_time_three_times() {
    let apia = location(-13.8333, -171.7667, tz::get!("Pacific/Apia"));
    for (at, offset, index) in [
        ("1892-07-04T05:11:18.132686137Z", "+12:33:04", ""),
        ("1892-07-05T05:11:18.132686137Z", "-11:26:56", ""),
        ("1892-07-06T05:11:18.132686137Z", "-11:26:56", "[2]"),
    ] {
        let expected = BadiMoment::at(moment(at), &apia).unwrap();
        assert_eq!(expected.to_string(), apia_text(offset, index));
        assert_reads(&apia_text(offset, index), &expected);
        // The index comes before the `~` of an approximate location.
        let expected = BadiMoment::at(moment(at), &apia.clone().approximate()).unwrap();
        assert_reads(&apia_text(offset, &format!("{index}~")), &expected);
    }
}

// An index counts any number of moments, of those at the same offset only.
// Stockholm's moments, at another offset, are not counted with Lima's.
#[test]
fn an_index_counts_the_moments_at_one_offset() {
    let at = |text, place: &Location| BadiMoment::at(moment(text), place).unwrap();
    let lima = [
        at("2027-11-20T12:00:00Z", &lima()),
        at("2027-11-21T12:00:00Z", &lima()),
        at("2027-11-22T12:00:00Z", &lima()),
    ];
    let stockholm = [
        at("2027-11-19T12:00:00Z", &stockholm()),
        at("2027-11-21T18:00:00Z", &stockholm()),
    ];
    let mut moments = [lima.as_slice(), stockholm.as_slice()].concat();
    moments.sort();
    let moments = LocalMoments::Multiple(moments);
    for (index, expected) in (1..).zip(&lima) {
        let offset = expected.zoned_date_time().offset();
        assert_eq!(expected.index_in(moments.clone()), Some(index));
        assert_eq!(
            BadiMoment::with_index(moments.clone(), offset, index).as_ref(),
            Some(expected)
        );
        assert_eq!(BadiMoment::with_index(moments.clone(), offset, 4), None);
    }
}

// `[1]` is the first moment, as no index is, and is written without one.
#[test]
fn the_first_moment_may_have_an_index() {
    for (text, with_index) in [
        (LIMA.to_string(), LIMA.replace("](", "][1](")),
        (apia_text("-11:26:56", ""), apia_text("-11:26:56", "[1]")),
        (apia_text("-11:26:56", "~"), apia_text("-11:26:56", "[1]~")),
    ] {
        let expected: BadiMoment = text.parse().unwrap();
        let read: BadiMoment = with_index.parse().unwrap();
        assert_eq!(read, expected, "{with_index}");
        assert_eq!(read.location(), expected.location(), "{with_index}");
        assert_eq!(read.to_string(), text);
    }
}

// An index counts from 1, in plain digits, and comes after the time zone.
#[test]
fn an_index_in_another_form_is_refused() {
    for marks in [
        "[0]", "[00]", "[01]", "[-1]", "[+2]", "[2.0]", "[ 2]", "[]", "[2nd]", "[٢]", "[2][2]",
        "~[2]",
    ] {
        let text = apia_text("-11:26:56", marks);
        assert_matches!(
            text.parse::<BadiMoment>(),
            Err(Error::MomentTextInvalid(refused)) if refused == text,
            "{text}"
        );
    }
}

// An index past the last moment at that offset, however large. At 23:30 in
// Chile there is one moment at each of two offsets, so neither has a second.
#[test]
fn an_index_past_the_last_moment_is_refused() {
    let santiago = "[America/Santiago][2](33.4489S,70.6693W)";
    for text in [
        apia_text("+12:33:04", "[2]"),
        apia_text("-11:26:56", "[3]"),
        apia_text("-11:26:56", "[99999999999999999999999999]"),
        format!("184-01-15T23:30:00-03:00{santiago}"),
        format!("184-01-15T23:30:00-04:00{santiago}"),
    ] {
        assert_matches!(
            text.parse::<BadiMoment>(),
            Err(Error::TextConflicting),
            "{text}"
        );
    }
}

// Clocks in Chile go back from midnight to 23:00 on Saturday 3 April 2027
// (IANA, `southamerica`), so 23:30 comes twice. The offset tells them apart.
#[test]
fn the_same_clock_time_at_two_offsets() {
    let santiago = location(-33.4489, -70.6693, tz::get!("America/Santiago"));
    for offset in ["-03:00", "-04:00"] {
        let at = moment(&format!("2027-04-03T23:30:00{offset}"));
        let text = format!("184-01-15T23:30:00{offset}[America/Santiago](33.4489S,70.6693W)");
        assert_reads(&text, &BadiMoment::at(at, &santiago).unwrap());
    }
}

// Text that leaves out a part, or has one in another form, is refused. The
// coordinates are never guessed from the time zone.
#[test]
fn text_in_another_form_is_refused() {
    for text in [
        "",
        "184-14-01",
        "184-14-01T19:00:00",
        "184-14-01T19:00:00-05:00[America/Lima]",
        "184-14-01T19:00:00-05:00(12.0464S,77.0428W)",
        "184-14-01T19:00:00[America/Lima](12.0464S,77.0428W)",
        "184-14-01[America/Lima](12.0464S,77.0428W)",
        "184-14-01T19:00:00-05:00[America/Lima](12.0464S,77.0428W) ",
        "184-14-01T19:00:00-05:00[America/Lima](12.0464S,77.0428W",
        "184-14-01T19:00:00-05:00[America/Lima]~~(12.0464S,77.0428W)",
        "184-14-01T19:00:00-05:00~[America/Lima](12.0464S,77.0428W)",
    ] {
        assert_matches!(
            text.parse::<BadiMoment>(),
            Err(Error::MomentTextInvalid(refused)) if refused == text,
            "{text}"
        );
    }
}

// A part that is wrong in itself has its own error.
#[test]
fn a_part_that_is_wrong_is_refused() {
    let read = |from: &str, to: &str| LIMA.replace(from, to).parse::<BadiMoment>();
    for coordinates in ["", "12.0464S", "77.0428W,12.0464S", "-12.0464,-77.0428"] {
        assert_matches!(
            read("12.0464S,77.0428W", coordinates),
            Err(Error::CoordinatesTextInvalid(refused)) if refused == coordinates
        );
    }
    assert_matches!(
        read("184-14-01", "184-14"),
        Err(Error::DateTextInvalid(refused)) if refused == "184-14"
    );
    assert_matches!(read("12.0464S", "90.1S"), Err(Error::LatitudeInvalid));
    assert_matches!(read("77.0428W", "180.1W"), Err(Error::LongitudeInvalid));
    assert_matches!(
        read("184-14-01", "184-14-20"),
        Err(Error::DayInvalid { .. })
    );
    assert_matches!(
        read("184-14-01", "1156-14-01"),
        Err(Error::DateNotSupported)
    );
    assert_matches!(read("T19:00:00", "T25:00:00"), Err(Error::Jiff(_)));
    assert_matches!(read("America/Lima", "Mars/Olympus"), Err(Error::Jiff(_)));
    for zone in ["Etc/Unknown", "EST5EDT,M3.2.0,M11.1.0"] {
        assert_matches!(
            read("America/Lima", zone),
            Err(Error::TimeZoneTextInvalid(refused)) if refused == zone
        );
    }
}

// Parts that are right in themselves but don't fit together.
#[test]
fn parts_that_disagree_are_refused() {
    let day = month(184, 10, 16);
    let (start, end) = (day.start(&stockholm()), day.end(&stockholm()).unwrap());
    // In autumn the Sun sets earlier each day: a clock time between the two
    // sunsets is over before the day begins, and comes again after it ends.
    let never = end.time() + start.time().duration_since(end.time()) / 2;
    assert!(end.time() < never && never < start.time());
    for text in [
        format!(
            "{}+02:00[Europe/Stockholm](59.3293N,18.0686E)",
            BadiDateTime::new(day, never)
        ),
        // Lima is on UTC−5 all year.
        LIMA.replace("-05:00", "-04:00"),
        // 19:00 comes once on this date.
        LIMA.replace("[America/Lima]", "[America/Lima][2]"),
    ] {
        assert_matches!(
            text.parse::<BadiMoment>(),
            Err(Error::TextConflicting),
            "{text}"
        );
    }
}
