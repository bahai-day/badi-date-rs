# Sources for the official dates

## Primary sources

- **Rules:** The Universal House of Justice, letter of 10 July 2014 to the
  Bahá’ís of the World:
  https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1
  - Naw-Rúz: the day of the vernal equinox, with Ṭihrán as the point of
    reference.
  - Twin Holy Birthdays: "the first and the second day following the
    occurrence of the eighth new moon after Naw-Rúz, as determined in advance
    by astronomical tables using Ṭihrán as the point of reference."
  - Other Holy Days: fixed Badí' dates (Riḍván 13 Jalál to 5 Jamál,
    Declaration of the Báb 8 ‘Aẓamat, Ascension of Bahá’u’lláh 13 ‘Aẓamat,
    Martyrdom of the Báb 17 Raḥmat, Day of the Covenant 4 Qawl, Ascension of
    ‘Abdu’l‑Bahá 6 Qawl).
  - "A table prepared at the Bahá’í World Centre that sets out the dates for
    Naw-Rúz and the Twin Holy Birthdays covering half a century will be
    provided to all National Spiritual Assemblies in due course."
- **Dates for 172–221 BE (2015–2064):** The Bahá’í Calendar, bahai.org:
  https://www.bahai.org/action/devotional-life/calendar. Pick a year in its
  menu to see that year's Naw-Rúz, Twin Holy Birthdays and Ayyám-i-Há.

## `bahai-org-dates-172-221.tsv`

The 50-year table behind bahai.org's calendar page, one row per Badí' year:
Naw-Rúz, Birth of the Báb, Birth of Bahá’u’lláh, first and last day of
Ayyám-i-Há. Each date is the Gregorian day on which that Badí' day ends; the
Badí' day begins at sunset the evening before.

- Downloaded 2026-12-15 from the page's script
  `https://www.bahai.org/component---src-pages-languages-json-language-action-devotional-life-calendar-tsx-5ff8cfaf9cd8f7d1bd14.js`.
  The table is the JSON array in `JSON.parse('[{"bahaiEra":172,...}]')`.
  Dates there are DD/MM/YYYY; here they are YYYY-MM-DD. Nothing else changed.
- The script's file name changes when the site is rebuilt. To find it again,
  open the calendar page, open the browser's network tab, and search the
  loaded scripts for `bahaiEra`.
- The page does no astronomy. Other Holy Days and the first day of each month
  come from two fixed lists (Naw-Rúz on 20 or 21 March); the Fast begins the
  day after Ayyám-i-Há ends.

## How the crate is checked

`tests/official_dates.rs` checks Naw-Rúz, both Twin Holy Birthdays, and the
first and last day of Ayyám-i-Há for every year 172–221 against this file.

## Secondary copies (not official)

The World Centre table, "Bahá’í Dates 172 to 221 B.E.", is not on any
official site. Two private copies match bahai.org on every date:

- 19months.com: https://19months.com/Baha'i%20Dates%20172%20to%20221%20B%20E%20.pdf
  (PDF created 11 December 2014).
- bahai-library.com: https://bahai-library.com/pdf/uhj/uhj_bahai_dates_172-221.pdf
  (retyped in 2021). Its Table B gives 1 ‘Alá’ as 1 or 2 March; the original
  says "see below" (the day after Ayyám-i-Há), and the retyped dates are
  wrong in 23 of the 50 years.
