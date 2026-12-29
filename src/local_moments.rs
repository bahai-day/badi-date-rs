use std::{
    array,
    iter::{Chain, Flatten},
    vec,
};

/// The result of resolving a wall-clock time on a Badí‘ date at a location.
///
/// Near sunset (when sunset moves later or earlier than the day before) or
/// during a daylight saving time transition, a given wall-clock time on a
/// Badí‘ date can occur zero, one, or two times. A repeated civil day can
/// produce three or more occurrences.
///
/// In [`LocalMoments::Two`], `earlier` is always chronologically before
/// `later`. All variants with more than one moment are in chronological order.
/// The moments can fall on different Gregorian calendar days, not only during
/// a daylight saving time fold.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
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
    /// The wall-clock time occurs at least three times, in chronological order
    /// and without duplicate moments.
    Multiple(Vec<T>),
}

impl<T> LocalMoments<T> {
    /// Returns the moment if there is exactly one, or `None` otherwise.
    pub fn one(self) -> Option<T> {
        match self {
            Self::One(moment) => Some(moment),
            Self::None | Self::Two { .. } | Self::Multiple(_) => None,
        }
    }

    /// Returns the first moment, or `None` if the wall-clock time never occurs.
    pub fn earliest(self) -> Option<T> {
        match self {
            Self::None => None,
            Self::One(moment)
            | Self::Two {
                earlier: moment, ..
            } => Some(moment),
            Self::Multiple(moments) => moments.into_iter().next(),
        }
    }

    /// Returns the last moment, or `None` if the wall-clock time never occurs.
    pub fn latest(self) -> Option<T> {
        match self {
            Self::None => None,
            Self::One(moment) | Self::Two { later: moment, .. } => Some(moment),
            Self::Multiple(mut moments) => moments.pop(),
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
            Self::Multiple(moments) => {
                LocalMoments::Multiple(moments.into_iter().map(convert).collect())
            }
        }
    }
}

/// Gives every moment in chronological order.
impl<T> IntoIterator for LocalMoments<T> {
    type Item = T;
    type IntoIter = Chain<Flatten<array::IntoIter<Option<T>, 2>>, vec::IntoIter<T>>;

    fn into_iter(self) -> Self::IntoIter {
        let (moments, multiple) = match self {
            Self::None => ([None, None], Vec::new()),
            Self::One(moment) => ([Some(moment), None], Vec::new()),
            Self::Two { earlier, later } => ([Some(earlier), Some(later)], Vec::new()),
            Self::Multiple(moments) => ([None, None], moments),
        };
        moments.into_iter().flatten().chain(multiple)
    }
}
