/// The moments at which one wall-clock time occurs at a location.
///
/// `Two` is ordered from earlier to later. The two moments can fall on two
/// different Gregorian days, not only in a daylight-saving fold.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum LocalMoments<T> {
    /// The wall-clock time never occurs.
    None,
    /// The wall-clock time occurs once.
    One(T),
    /// The wall-clock time occurs twice, earlier moment first.
    Two {
        /// The earlier occurrence.
        earlier: T,
        /// The later occurrence.
        later: T,
    },
}

impl<T> LocalMoments<T> {
    /// The contained moment only when there is exactly one.
    pub fn one(self) -> Option<T> {
        match self {
            Self::One(moment) => Some(moment),
            Self::None | Self::Two { .. } => None,
        }
    }

    /// The one moment, or the earlier of two.
    pub fn earliest(self) -> Option<T> {
        match self {
            Self::None => None,
            Self::One(moment)
            | Self::Two {
                earlier: moment, ..
            } => Some(moment),
        }
    }

    /// The one moment, or the later of two.
    pub fn latest(self) -> Option<T> {
        match self {
            Self::None => None,
            Self::One(moment) | Self::Two { later: moment, .. } => Some(moment),
        }
    }

    /// Transforms each contained moment, preserving how many there are.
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
