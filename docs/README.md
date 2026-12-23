# Sources for the official dates

## Primary sources

- **Rules:** The Universal House of Justice, letter of 10 July 2014 to the
  Bahá’ís of the World:
  https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1
  - Start: "The setting of the sun on 20 March 2015 will signalize the end
    of the year 171 … We call upon the Bahá’ís of the East and West to adopt,
    on that auspicious occasion, the provisions that will unite them in the
    common implementation of the Badí‘ calendar."
  - Naw-Rúz: "“The Festival of Naw-Rúz falleth on the day that the sun
    entereth the sign of Aries,” Bahá’u’lláh explains in His Most Holy Book,
    “even should this occur no more than one minute before sunset.” … We have
    decided that Ṭihrán, the birthplace of the Abhá Beauty, will be the spot
    on the earth that will serve as the standard for determining, by means of
    astronomical computations from reliable sources, the moment of the vernal
    equinox in the northern hemisphere and thereby the day of Naw-Rúz for the
    Bahá’í world."
  - Twin Holy Birthdays: "the first and the second day following the
    occurrence of the eighth new moon after Naw-Rúz, as determined in advance
    by astronomical tables using Ṭihrán as the point of reference."
  - Other Holy Days: fixed Badí‘ dates (Riḍván 13 Jalál to 5 Jamál,
    Declaration of the Báb 8 ‘Aẓamat, Ascension of Bahá’u’lláh 13 ‘Aẓamat,
    Martyrdom of the Báb 17 Raḥmat, Day of the Covenant 4 Qawl, Ascension of
    ‘Abdu’l‑Bahá 6 Qawl).
  - Sunset: "previous guidance and clarifications pertaining to the calendar
    … remain binding, such as the beginning of the day at sunset".
  - "A table prepared at the Bahá’í World Centre that sets out the dates for
    Naw-Rúz and the Twin Holy Birthdays covering half a century will be
    provided to all National Spiritual Assemblies in due course."
- **Dates celebrated in the West before 172 BE:** *Messages from the
  Universal House of Justice 1963–1986*:
  https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/muhj-1963-1986/muhj-1963-1986.pdf
  - Glossary (by the volume's editors), "Naw-Rúz": "it is celebrated in the
    West on 21 March, until such time as the Universal House of Justice fixes
    the standard for the date throughout the world in accordance with
    astronomical data."
  - Glossary, "Holy Day": "The anniversary of the Birth of the Báb,
    20 October"; "The anniversary of the Birth of Bahá’u’lláh, 12 November".
  - The Universal House of Justice, "Laws of the Kitáb-i-Aqdas Not Binding in
    the West", ¶147.16: "The Bahá’í Festivals are being celebrated by the
    western friends on their anniversaries in the Gregorian calendar until
    such time as the Universal House of Justice deems it desirable to pass
    supplementary legislation necessary for the full implementation of the
    Badí‘ calendar."
- **Ayyám-i-Há:** Bahá’u’lláh, *The Kitáb-i-Aqdas*, ¶16 and notes 27–28,
  retrieved 2026-12-23:
  https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/12
  - ¶16: "Let the days in excess of the months be placed before the month of
    fasting."
  - Note 28: "Known as the Ayyám-i-Há (the Days of Há), the Intercalary
    Days".
  - Note 27: "The year consists of 19 months of 19 days each (i.e. 361
    days), with the addition of four extra days (five in a leap year)."
  - The year runs from one Naw-Rúz to the next; the 19 months take 361 days
    and Ayyám-i-Há holds the rest. Before 172 BE, with Naw-Rúz on 21 March,
    the year has 366 days when its February has 29 days and 365 otherwise,
    so Ayyám-i-Há has 5 days or 4.
- **Dates for 172–221 BE (2015–2064):** The Bahá’í Calendar, bahai.org:
  https://www.bahai.org/action/devotional-life/calendar. Pick a year in its
  menu to see that year's Naw-Rúz, Twin Holy Birthdays and Ayyám-i-Há.

## `bahai-org-dates-172-221.tsv`

The 50-year table behind bahai.org's calendar page, one row per Badí‘ year:
Naw-Rúz, Birth of the Báb, Birth of Bahá’u’lláh, first and last day of
Ayyám-i-Há. Each date is the Gregorian day on which that Badí‘ day ends; the
Badí‘ day begins at sunset the evening before.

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
