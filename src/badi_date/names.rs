//! Picking a name from the fixed lists of months, weekdays and years.
//!
//! Each name has three forms ("Formatting" in `docs/design.md`): the name as
//! the language writes it, Shoghi Effendi's transliteration, and the
//! meaning in the language. Only the language counts, not the region.

use icu_locale_core::{LanguageIdentifier, subtags};

/// The entry at `index`, or "" past the end (never reached: each list has
/// one entry per value).
pub(crate) fn listed(list: &[&'static str], index: usize) -> &'static str {
    list.get(index).copied().unwrap_or_default()
}

/// The name as the language writes it: in English, the transliteration; in
/// Arabic, the Arabic word; in a language the crate doesn't have, the
/// transliteration.
pub(crate) fn name_in(
    language: &LanguageIdentifier,
    transliteration: &'static str,
    arabic: &'static str,
) -> &'static str {
    if language.language == subtags::language!("ar") {
        arabic
    } else {
        transliteration
    }
}

/// The meaning in the language: in English, the English meaning; in Arabic,
/// the Arabic word itself, as in badiDate; in a language the crate doesn't
/// have, the transliteration.
pub(crate) fn meaning_in(
    language: &LanguageIdentifier,
    transliteration: &'static str,
    english: &'static str,
    arabic: &'static str,
) -> &'static str {
    if language.language == subtags::language!("en") {
        english
    } else if language.language == subtags::language!("ar") {
        arabic
    } else {
        transliteration
    }
}
