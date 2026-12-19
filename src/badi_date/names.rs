//! Picking a name from the fixed lists of months, weekdays and years.

use icu_locale_core::{LanguageIdentifier, subtags};

/// The entry at `index`, or "" past the end (never reached: each list has
/// one entry per value).
pub(crate) fn listed(list: &[&'static str], index: usize) -> &'static str {
    list.get(index).copied().unwrap_or_default()
}

/// The name in a language, by its language tag: English or Arabic; in any
/// other language, the transliteration. Only the language counts, not the
/// region.
pub(crate) fn in_language(
    language: &LanguageIdentifier,
    english: &'static str,
    arabic: &'static str,
    transliteration: &'static str,
) -> &'static str {
    if language.language == subtags::language!("en") {
        english
    } else if language.language == subtags::language!("ar") {
        arabic
    } else {
        transliteration
    }
}
