# Format codes

The codes for formatting a Badí‘ date as text, such as `%-d %B %Y` →
"5 Qawl 183".

Each code is taken from strftime as chrono has it,[^chrono] or from
Python's badidatetime[^badidatetime], wherever the meaning is the same.
A code that means something else there is not used, so a format written
from habit never prints the wrong thing: it is an error.

Examples are for 5 Qawl 183, a Friday (Istiqlál), year 12 (Javáb) of
Váḥid 10 of Kull-i-S͟hay’ 1.

## Numbers

| Code  | Gives                                 | Example   | Taken from |
|-------|---------------------------------------|-----------|------------|
| `%Y`  | year, at least 3 digits               | 183       | `%Y`; zero-padded as in strftime[^chrono] |
| `%m`  | month, 2 digits; Ayyám-i-Há is 00     | 14        | `%m`; Ayyám-i-Há 0 as in badidatetime |
| `%d`  | day, 2 digits                         | 05        | `%d` |
| `%e`  | day, space-padded                     | " 5"      | `%e` |
| `%j`  | day of the year, 3 digits             | 252       | `%j` |
| `%u`  | weekday, 1–7 from Jalál               | 7         | `%u`; Jalál 1 as in badidatetime |
| `%:K` | Kull-i-S͟hay’, unpadded                | 1         | badidatetime `%:K` |
| `%:V` | Váḥid, 2 digits                       | 10        | badidatetime `%:V` |
| `%:y` | year in the Váḥid, 2 digits           | 12        | the colon marks the cycles, as in badidatetime |

## Names

Each name has three forms. The plain code gives the name as the chosen
language writes it, as strftime's `%B` and `%A` do. The tilde (`~`) gives
Shoghi Effendi's transliteration, the same in every language. The equals
sign (`=`) gives the meaning in the chosen language.

| Name              | As the language writes it | Transliteration | Meaning |
|-------------------|---------------------------|-----------------|---------|
| Month             | `%B` → Qawl               | `%~B` → Qawl    | `%=B` → Speech |
| Weekday           | `%A` → Istiqlál           | `%~A` → Istiqlál | `%=A` → Independence |
| Year in the Váḥid | `%:Y` → Javáb             | `%~:Y` → Javáb  | `%=:Y` → Answer |

The examples are in English. In Arabic, `%B` gives the Arabic word and
`%~B` still gives Qawl. No library checked uses `~` or `=` in a code.

Built-in languages for `format_localized` and
[BadiDate::parse_from_str_localized](crate::BadiDate::parse_from_str_localized)
are English (`langid!("en")`) and Arabic (`langid!("ar")`). Only the language
subtag counts, so `ar-EG` matches Arabic. For any other language tag:

- Plain codes (`%B`, `%A`, `%:Y`) print the transliteration (`Qawl`).
- Transliteration codes (`%~B`) are unchanged.
- Meaning codes (`%=B`) print the English meaning (`Speech`).

Numbers always print with American Standard Code for Information Interchange
(ASCII) digits (`0`–`9`), and literal text in a
format string is copied unchanged, also in Arabic
(`"استقلال, 5 قول (قول) 183"`). Parsing with `parse_from_str_localized`
reads the same names and fallbacks. See [Named](crate::Named).

## Shortcuts and signs

| Code       | Gives                         | Example    | Taken from |
|------------|-------------------------------|------------|------------|
| `%F`       | `%0Y-%m-%d`                   | 183-14-05  | `%F`; the same as the date's plain text form |
| `%-` `%0` `%_` | before a number code: no padding, zeros, spaces | `%-d` → 5, `%-Y` → 183 | chrono's padding signs |
| `%%`       | a percent sign                | %          | `%%` |
| `%n` `%t`  | a new line, a tab             |            | `%n` `%t` |

`%Y` pads the year to at least 3 digits: 019 for 19 BE. `%-Y` removes the padding.

## Times

A date-time's format also takes chrono's time codes, which print as in
chrono.[^chrono] Examples are for 14:05:09.026490.

| Code                       | Gives                                   | Example       |
|----------------------------|-----------------------------------------|---------------|
| `%H`                       | hour, 2 digits                          | 14            |
| `%k`                       | hour, space-padded                      | 14            |
| `%I`                       | hour on a 12-hour clock, 2 digits       | 02            |
| `%l`                       | hour on a 12-hour clock, space-padded   | " 2"          |
| `%P` `%p`                  | am or pm; AM or PM                      | pm, PM        |
| `%M`                       | minute, 2 digits                        | 05            |
| `%S`                       | second, 2 digits                        | 09            |
| `%f`                       | nanoseconds, 9 digits                   | 026490000     |
| `%.f`                      | fraction of a second: 3, 6 or 9 digits, as few as it needs | .026490 |
| `%.3f` `%.6f` `%.9f`       | fraction of a second: 3, 6 or 9 digits  | .026          |
| `%R` `%T`                  | `%H:%M`, `%H:%M:%S`                     | 14:05, 14:05:09 |

The padding signs work on the numbers, as on a date's.

## Time zones

A `BadiMoment`'s format also takes chrono's time zone codes, which print
as in chrono for its moment on the location's clock.[^chrono] Examples are
for Tokyo (`Asia/Tokyo`).

| Code    | Gives                       | Example   |
|---------|-----------------------------|-----------|
| `%Z`    | the zone's abbreviation     | JST       |
| `%z`    | offset from Coordinated Universal Time (UTC) | +0900     |
| `%:z`   | offset with a colon         | +09:00    |
| `%::z`  | offset with seconds         | +09:00:00 |
| `%:::z` | offset in hours             | +09       |

## Errors

Parsing a format string returns an error for:

- any code not listed here, including the short names `%b`, `%h` and `%a`
  (always 3 letters in strftime), `%y` and `%C` (the year's last two
  digits and its century), and the week numbers `%U`, `%W`, `%V` and `%G`;
  chrono's locale formats `%X`, `%r` and `%c`; `%+` and `%s`; and `%3f`,
  `%6f` and `%9f`, whose pieces chrono keeps private;
- a padding sign on a name, a shortcut, a time zone code or text, as in
  chrono;
- a time code in a date's format;
- a time zone code in a date's or a `BadiDateTime`'s format, which
  have no time zone.

[^chrono]: chrono 0.4.46, `src/format/strftime.rs`, the table of
    specifiers and the padding modifiers `%-?`, `%_?` and `%0?`; `%+` is
    the full ISO 8601 date and time,
    <https://docs.rs/chrono/0.4.46/chrono/format/strftime/index.html>,
    retrieved 19 December 2026.

[^badidatetime]: Carl J. Nobile, badidatetime (Python),
    `docs/source/documentation.rst`: `%B` "Full month name" Bahá, `%A`
    Jalál, `%u` "[1(Jalál), 7]", `%:K` "Kull-i-Shay", `%:V` "Váḥid as a
    zero-padded decimal number", `%V` the week, `%y` "Year without
    century", `%Y` "zero-padded" 0001; month 0 is Ayyám-i-Há
    (`badidatetime/_timedateutils.py`, `MONTHNAMES`); commit aaaaa2f,
    <https://github.com/cnobile2012/bahai-calendar>, retrieved
    18 December 2026.
