use std::{array, iter::Flatten};

/// The result of resolving a wall-clock time on a Badí‘ date at a location.
///
/// Near sunset (when sunset moves later or earlier than the day before) or
/// during a daylight saving time transition, a given wall-clock time on a
/// Badí‘ date can occur zero, one, or two times.
///
/// In [`LocalMoments::Two`], `earlier` is always chronologically before
/// `later`. Note that the two moments can fall on two different Gregorian
/// calendar days, not only during a daylight saving time fold.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum LocalMoments<T> {
    /// The wall-clock time does not occur on this date at this location.
    None,
    /// The wall-clock time occurs exactly once.
    One(T),
    /// The wall-clock time occurs twice, ordered from earlier to later.
    Two {
        /// The earlier occurrence.
        earlier: T,
        /// The later occurrence.
        later: T,
    },
}

impl<T> LocalMoments<T> {
    /// Returns the moment if there is exactly one, or `None` if there are zero or two.
    pub fn one(self) -> Option<T> {
        match self {
            Self::One(moment) => Some(moment),
            Self::None | Self::Two { .. } => None,
        }
    }

    /// Returns the single moment, the earlier of two moments, or `None`.
    pub fn earliest(self) -> Option<T> {
        match self {
            Self::None => None,
            Self::One(moment)
            | Self::Two {
                earlier: moment, ..
            } => Some(moment),
        }
    }

    /// Returns the single moment, the later of two moments, or `None`.
    pub fn latest(self) -> Option<T> {
        match self {
            Self::None => None,
            Self::One(moment) | Self::Two { later: moment, .. } => Some(moment),
        }
    }

    /// Maps a function over each contained moment, preserving the variant.
    pub fn map<U>(self, mut convert: impl FnMut(T) -> U) -> LocalMoments<U> {
        match self {
            Self::None => LocalMoments::None,
            Self::One(moment) => LocalMoments::One(convert(moment)),
            Self::Two { earlier, later } => LocalMoments::Two {
                earlier: convert(earlier),
                later: convert(later),
            },
        }
    }
}

/// Gives the moments in order: none, one, or the earlier and then the later.
impl<T> IntoIterator for LocalMoments<T> {
    type Item = T;
    type IntoIter = Flatten<array::IntoIter<Option<T>, 2>>;

    fn into_iter(self) -> Self::IntoIter {
        let moments = match self {
            Self::None => [None, None],
            Self::One(moment) => [Some(moment), None],
            Self::Two { earlier, later } => [Some(earlier), Some(later)],
        };
        moments.into_iter().flatten()
    }
}
