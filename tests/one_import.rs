// One import is enough for every shared method on all three date types
// ("Types" in docs/design.md).

use badi_date::BadiDateLike;

macro_rules! call_every_method {
    ($value:expr) => {{
        let value = $value;
        let _ = (
            value.year(),
            value.month(),
            value.day(),
            value.day_of_year(),
        );
        let _ = (value.is_confirmed(), value.is_feast());
        let _ = value.with_year(182);
        let _ = value.with_month(badi_date::BadiMonth::Month(2));
        let _ = value.with_day(2);
        let _ = value.with_ymd(182, badi_date::BadiMonth::Month(2), 2);
        let _ = value.with_year_and_doy(182, 2);
        let _ = (value.next_feast(), value.previous_feast());
        let _ = value.previous_or_current_feast();
        let _ = (value.next_naw_ruz(), value.previous_naw_ruz());
        let _ = value.add_days(1);
        let _ = value.add_months(1, badi_date::DayChangeAction::Keep, true);
        let _ = value.add_years(1);
        let _ = (value.next_month(true), value.previous_month(true));
        let _ = (value.next_day(), value.previous_day());
        let _ = (
            value.holy_day(),
            value.next_holy_day(),
            value.previous_holy_day(),
        );
        let _ = value.events();
        let _ = (
            value.next_day_with_events(),
            value.previous_day_with_events(),
        );
    }};
}

#[test]
fn one_import_is_enough() {
    let date = badi_date::NaiveBadiDate::new(181, badi_date::BadiMonth::Month(1), 1).unwrap();
    let time = chrono::NaiveTime::from_hms_opt(12, 0, 0).unwrap();
    let location = badi_date::Location::new(
        badi_date::Coordinates::new(39.613319, -105.016647).unwrap(),
        chrono_tz::America::Denver,
    );
    call_every_method!(date.clone());
    call_every_method!(date.and_time(time));
    call_every_method!(
        date.and_time(time)
            .and_location(&location)
            .unwrap()
            .single()
            .unwrap()
    );
}
