use badi_date::{
    BadiDateTime, BadiMonth, BahaiHolyDay, Coordinates, HolyDayProviding, Location, NaiveBadiDate,
};
use chrono::TimeZone;
use chrono_tz::Tz;

fn main() {
    // Replace with your place: its WGS-84 coordinates and time zone
    let denver: Tz = "America/Denver".parse().unwrap();
    let littleton = Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), denver);

    // A specific moment before sunset
    let date = denver.with_ymd_and_hms(2024, 3, 19, 18, 0, 0).unwrap();
    let badi = BadiDateTime::from_datetime(&date, &littleton).unwrap();
    assert_eq!(
        badi.date(),
        NaiveBadiDate::new(180, BadiMonth::Month(19), 19).unwrap()
    );
    println!("date: {date:?}\nbadi: {badi:?}");

    // Now, and the sunsets that begin and end today's Badí' date
    let now = BadiDateTime::from_datetime(&chrono::Utc::now(), &littleton).unwrap();
    let start = now.date().start(&littleton).unwrap();
    let end = now.date().end(&littleton).unwrap();
    assert!(start <= now && now < end);
    println!("now: {now:?}\nstart: {start:?}\nend: {end:?}");

    // Location off: only the time zone is known, so use its main city
    let approximate = Location::approximate_from_time_zone(denver).unwrap();
    assert!(approximate.is_approximate());
    let badi = BadiDateTime::from_datetime(&date, &approximate).unwrap();
    println!("approximate: {badi:?}");

    // Declaration of the Báb
    let declaration = NaiveBadiDate::new(181, BadiMonth::Month(4), 8).unwrap();
    assert_eq!(
        declaration.holy_day(),
        Some(BahaiHolyDay::DeclarationOfTheBab),
    );
    assert!(declaration.holy_day().unwrap().work_suspended());

    let naw_ruz = NaiveBadiDate::new(182, BadiMonth::Month(1), 1).unwrap();
    let ascension = naw_ruz.previous_holy_day().unwrap();
    assert_eq!(
        ascension,
        NaiveBadiDate::new(181, BadiMonth::Month(14), 6).unwrap()
    );
    assert_eq!(
        ascension.holy_day(),
        Some(BahaiHolyDay::AscensionOfAbdulBaha),
    );
    assert!(!ascension.holy_day().unwrap().work_suspended());
}
