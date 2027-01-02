# Official translations of the calendar words

What official Bahá’í sources give, by language. Which ones the crate
accepts: "Names in other languages only from official sources" below.
All retrieved 2026-12-23, except where a later date is given.

## What each language has

| Language | Months | Ayyám-i-Há | Holy Days | Era | Weekdays, years, Váḥid, Kull-i-S͟hay’ |
|---|---|---|---|---|---|
| Arabic (ar) | all 19 | yes | all 11 | yes | all, but only 2 of the years |
| Persian (fa) | all 19, with meanings | yes | all 11 | yes | none |
| Chinese (zh) | all 19, meanings in English | yes | all 11 | yes | none |
| Russian (ru) | all 19, with meanings (Esslemont) | yes | in running text | yes | none |
| French (fr) | ‘Alá’, Bahá only | yes | in running text | yes | none |
| Spanish (es) | ‘Alá’, Bahá only | yes | in running text | yes | none |
| Portuguese (pt) | ‘Alá’, Bahá only | yes | in running text | none | none |
| German (de) | ‘Alá’, Bahá only | yes | in running text | none | none |

"In running text" means the names appear inside sentences of the
Kitáb-i-Aqdas notes, not as a list of titles.

The Bahá’í World vol. 18, "Bahá’í Calendar, Festivals and Dates of
Historical Significance", pp. 598–601, gives the weekdays, years, Váḥid
and Kull-i-S͟hay’ only in transliteration with English meanings, the same
as the crate's English lists. The Persian, French, Spanish, Portuguese and
Russian Aqdas notes refer readers to vol. 18 for the month and weekday
names; the German refers to vol. 20.

## Arabic (ar)

The names are Arabic words, so Arabic gives the names themselves, not
translations. Two books give them, both in
[Works Cited](docs/sources/README.md).

**The calendar:** the letter of Nabíl in *Amr va Khalq*.

- Months: 1 شهر البهاء, 2 شهر الجلال, 3 شهر الجمال, 4 شهر العظمة,
  5 شهر النور, 6 شهر الرحمة, 7 شهر الكلمات, 8 شهر الكمال, 9 شهر الأسماء,
  10 شهر العزّة, 11 شهر المشيّة, 12 شهر العلم, 13 شهر القدرة, 14 شهر القول,
  15 شهر المسائل, 16 شهر الشرف, 17 شهر السلطان, 18 شهر الملك, 19 شهر العلاء.
- Weekdays: 1 يوم الجلال, 2 يوم الجمال, 3 يوم الكمال, 4 يوم الفضال,
  5 يوم العدال, 6 يوم الاستجلال, 7 يوم الاستقلال.
- Cycles, with the compiler's note: Váḥid واحد, Kull-i-S͟hay’ كلّشئ.
- Years: the note names two, باب (5) and ابد (7), from Nabíl's other writings.
  How the crate spells all 19 is at the top of `src/year_name.rs`.

**Ayyám-i-Há and the Holy Days:** *Understanding the Bahá’í Faith*. It has the
months and weekdays too, and writes month 11 المشيئة.

- Ayyám-i-Há: أيّام الهاء.
- Era: التاريخ البهائي, from 1844.
- Holy Days: عيد النوروز; عيد الرضوان (اليوم الأول والتاسع والثاني عشر);
  عيد بعثة حضرة الباب; صعود حضرة بهاء الله; استشهاد حضرة الباب;
  مولد حضرة الباب; مولد حضرة بهاء الله; يوم الميثاق; صعود حضرة عبدالبهاء.

The crate writes each name without شهر (month), يوم (day), ال (the) and the
vowel marks.

## Persian (fa)

Source: bahai.org, "تقویم بهائی",
<https://www.bahai.org/fa/action/devotional-life/calendar>.

| # | Name | Meaning as printed |
|---|---|---|
| 1 | بهاء | جلال و شکوه |
| 2 | جلال | جلال |
| 3 | جمال | زیبایی |
| 4 | عزمت | شکوه |
| 5 | نور | نور |
| 6 | رَحمت | رحمت |
| 7 | کلمات | کلمات |
| 8 | کمال | کمال |
| 9 | اسمأء | اسامی |
| 10 | عزّت | توانایی |
| 11 | مشیّت | وصیتنامه |
| 12 | علم | دانش |
| 13 | قدرت | قدرت |
| 14 | قول | سخنرانی |
| 15 | مَسائل | سؤالات |
| 16 | شرف | شرافت |
| 17 | سلطان | حاکمیت |
| 18 | ملک | سلطه |
| – | ایام هاء | ایام مبارکه‌ی چهار روزه یا پنج روزه‌ی اضافی (ایام هاء) |
| 19 | علاء | بلندی |

Spelled as printed: month 4 عزمت, month 9 اسمأء, and the meaning of
month 11, وصیتنامه (testament).

Holy Days: نوروز; روز اوّلِ عید رضوان; روز نهم رضوان; دوازدهمین روز رضوان;
اظهار امر حضرت باب; صعود حضرت بهاءالله; شهادت حضرت باب; تولد حضرت باب;
ولادت حضرت بهاءالله; روز میثاق; صعود حضرت عبدالبهاء.

Era: دور بهائی, abbreviated د.ب.; a year is written "سال ۱۸۳ بدیع".

The Persian Kitáb-i-Aqdas notes 25–27 and 147–148
(<https://www.bahai.org/fa/library/authoritative-texts/bahaullah/kitab-i-aqdas/>)
add: شهرالعلاء (month 19), ايّام زائده (intercalary days), تقويم بديع
(Badí‘ calendar), عيد نوروز.

## Chinese (zh)

Source: bahai.org, "巴哈伊历法",
<https://www.bahai.org/zh/action/devotional-life/calendar>. The page leaves
the meanings in English.

1 耀月, 2 辉月, 3 美月, 4 宏月, 5 光月, 6 仁月, 7 言月, 8 完月, 9 名月,
10 能月, 11 意月, 12 知月, 13 力月, 14 语月, 15 问月, 16 尊月, 17 权月,
18 统月, Ayyám-i-Há 阿亚米哈 (闰日), 19 崇月.

Holy Days: 诺鲁孜; 里兹万节第一日; 里兹万节第九日; 里兹万节第十二日;
巴布宣示日; 巴哈欧拉升天日; 巴布殉道日; 巴布诞辰; 巴哈欧拉诞辰; 圣约日;
阿博都-巴哈升天日.

Era: 巴哈伊纪元 (简称B.E.).

## Russian (ru)

Months: J. E. Esslemont, «Бахаулла и Новая Эра», ch. 11 «Календарь бахай»,
pp. 172–173, published by the Bahá’í community of Russia,
<https://www.bahai.ru/public/uploads/books/bahaulla-i-novaja-jera.pdf>.

1 Баха — Великолепие; 2 Джалал — Слава; 3 Джамал — Красота; 4 Азамат —
Величие; 5 Нур — Свет; 6 Рахмат — Милость; 7 Калимат — Слова; 8 Камал —
Совершенство; 9 Асма — Имена; 10 Иззат — Мощь; 11 Машиййат — Воля;
12 Илм — Знание; 13 Кудрат — Могущество; 14 Каул — Речь; 15 Масаил —
Вопросы; 16 Шараф — Честь; 17 Султан — Владычество; 18 Мулк — Господство;
Вставные дни (Аййам-и-Ха); 19 Ала — Возвышенность.

Kitáb-i-Aqdas notes, «Китаб-и-Агдас. Наисвятая книга»,
<https://www.bahai.ru/public/uploads/books/kitab-i-agdas.docx>: календарь
Бади; Айам-и-Ха (Дни Ха), Вставные дни; Навруз; Праздник Ризван;
Провозглашение Баба; Рождество Баба; Рождество Бахауллы; Мученичество Баба;
Вознесение Бахауллы; День Завета; Уход Абдул-Баха; эра Бахаи.

## French (fr)

Bibliothèque bahá’íe de référence, <https://v2.bibliotheque-bahaie.fr/>:
"Le Très-Saint-Livre – Le Kitáb-i-Aqdas", notes 25–28; "Jours de
souvenance"; the French text of the Universal House of Justice's message of
10 July 2014.

le calendrier badí‘; Ayyám-i-Há (les jours de Há), les jours intercalaires;
le mois de ‘Alá’; le Naw-Rúz; le festival du Riḍván; la déclaration du Báb;
l’ascension de Bahá’u’lláh; le martyre du Báb; la naissance du Báb; la
naissance de Bahá’u’lláh; le jour de l’alliance; l’ascension de
‘Abdu’l-Bahá; l’ère bahá’íe. In dates, month names stay in transliteration
("le 17 Raḥmat").

## Spanish (es)

"El Kitáb-i-Aqdas – El Libro Más Sagrado", notes, Comunidad Bahá’í de
España, <https://bahai.es/wp-content/uploads/2014/12/El_Kitab-i-Aqdas.epub>.

el calendario badí‘; Ayyám-i-Há (los Días de Há), los días intercalares;
el mes de ‘Alá; el Naw-Rúz; la festividad de Riḍván; la Declaración del
Báb; el Nacimiento de Bahá’u’lláh, el Nacimiento del Báb (el Doble
Natalicio); el Martirio del Báb; la Ascensión de Bahá’u’lláh; el Día del
Convenio; el Fallecimiento de ‘Abdu’l-Bahá. bahai.org's Spanish year
selector writes "183 E.B.".

## Portuguese (pt)

"Kitáb-i-Aqdas", notes, Fé Bahá’í (Brasil),
<https://bahai.org.br/wp-content/uploads/2023/01/Kitab-i-Aqdas.pdf>.

o calendário Badí‘; Ayyám-i-Há (os Dias do Há), os Dias Intercalares; o mês
de ‘Alá’; o Naw-Rúz; o Festival de Riḍván; a Declaração do Báb; o
Nascimento de Bahá’u’lláh, o Nascimento do Báb (os Aniversários Gêmeos); o
Martírio do Báb; a Ascensão de Bahá’u’lláh; o Dia do Convênio; o Passamento
de ‘Abdu’l-Bahá.

## German (de)

"Kitáb-i-Aqdas", Erläuterungen, Bahá’í Online Bibliothek (Bahá’í-Gemeinde
Deutschland), <https://bibliothek.bahai.de/pubReader.php?titleLangUri=bah-ka-de>.

der Badí‘-Kalender; die Ayyám-i-Há (die Tage des Há), die Schalttage; der
Monat ‘Alá; Naw-Rúz; das Riḍván-Fest; die Verkündigung des Báb; die
Geburtstage Bahá’u’lláhs und des Báb; der Märtyrertod des Báb; das
Hinscheiden Bahá’u’lláhs; der Tag des Bundes; das Hinscheiden
‘Abdu’l-Bahás.

## Names in other languages only from official sources

A language gets the crate's names only from an official Bahá’í source.
Bahá’í names carry a spiritual meaning: the literal translation may not be
the one used, and one name can have more than one accepted translation, so
the crate makes none of its own. A language with no source is left out.
The other libraries' translations are not sources: badiDate and Glen
Little's badi-chrome-ext state none, and some of badi-chrome-ext's were
made with an artificial intelligence (AI) tool (<https://github.com/glittle/badi-chrome-ext>, pull
request #25).

Accepted:

- Arabic ([sources](#arabic-ar)): the months, Ayyám-i-Há and the weekdays;
  the years, which are Arabic words already, spelled from the
  transliteration.
- Persian and Chinese, from bahai.org's calendar pages: the month names,
  Ayyám-i-Há, the Holy Days and the era. Neither page has weekday or year
  names.[^bahai-org-calendars]
- Russian month names, from the Russian edition of J. E. Esslemont's
  *Bahá’u’lláh and the New Era*, published by the Bahá’í community of
  Russia.[^esslemont-ru]

[^bahai-org-calendars]: "تقویم بهائی",
    <https://www.bahai.org/fa/action/devotional-life/calendar>; "巴哈伊历法",
    <https://www.bahai.org/zh/action/devotional-life/calendar>; both
    retrieved 2026-12-23.

[^esslemont-ru]: «Бахаулла и Новая Эра», ch. 11 «Календарь бахай»,
    pp. 172–173,
    <https://www.bahai.ru/public/uploads/books/bahaulla-i-novaja-jera.pdf>,
    retrieved 2026-12-23.
