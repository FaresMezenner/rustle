/// A list specifying general categories of Interval errors.
use std::{cmp::Ordering, fmt};
#[derive(Debug)]
pub enum IntervalError {
    /// Start is not less than or equal to end
    StartEndRangeInvalid,
    /// Two intervals to be merged do not overlap
    NonOverlappingInterval,
}

/// A closed-interval [`start`, `end`] type used for representing a range of
/// values between `start` and `end` inclusively.
///
/// # Examples
///
/// You can create an `Interval` using `new`.
///
/// ```rust
/// let interval = Interval::new(1, 10).unwrap();
/// assert_eq!(interval.start, 1);
/// assert_eq!(interval.end, 10);
/// ```

#[derive(Debug, PartialEq)]
pub struct Interval<T> {
    pub start: T,
    pub end: T,
}

impl<T: fmt::Display> fmt::Display for Interval<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}, {}]", self.start, self.end)
    }
}

impl<T: PartialOrd> PartialOrd for Interval<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        } else if self.end < other.start {
            return Some(Ordering::Less);
        } else if self.start > other.end {
            return Some(Ordering::Greater);
        } else {
            None
        }
    }
}

impl<T: Clone + PartialOrd> Interval<T> {
    /// Creates a new `Interval` set to `start` and `end`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let interval = Interval::new(1, 10).unwrap();
    /// assert_eq!(interval.start, 1);
    /// assert_eq!(interval.end, 10);
    /// ```
    pub fn new(start: T, end: T) -> Result<Self, IntervalError> {
        if start <= end {
            Ok(Self { start, end })
        } else {
            Err(IntervalError::StartEndRangeInvalid)
        }
    }

    /// Checks if two intervals overlap. Overlapping intervals have at least
    /// one point in common.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let a = Interval::new(1, 3).unwrap();
    /// let b = Interval::new(3, 5).unwrap();
    /// assert_eq!(a.overlaps(&b), true);
    /// assert_eq!(b.overlaps(&a), true);
    /// ```
    ///
    /// ```rust
    /// let a = Interval::new(1, 5).unwrap();
    /// let b = Interval::new(2, 4).unwrap();
    /// assert_eq!(a.overlaps(&b), true);
    /// assert_eq!(b.overlaps(&a), true);
    /// ```
    ///
    /// ```rust
    /// let a = Interval::new(1, 3).unwrap();
    /// let b = Interval::new(4, 6).unwrap();
    /// assert_eq!(a.overlaps(&b), false);
    /// assert_eq!(b.overlaps(&a), true);
    /// ```
    pub fn overlaps(&self, other: &Interval<T>) -> bool {
        self.end >= other.start
    }

    /// Merges two intervals returning a new `Interval`.
    ///
    /// The merged `Interval` range includes the union of ranges from each
    /// `Interval`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let a = Interval::new(1, 3).unwrap();
    /// let b = Interval::new(3, 5).unwrap();
    /// let c = a.merge(&b).unwrap();
    /// assert_eq!(c.start, 1);
    /// assert_eq!(c.end, 5);
    /// ```
    pub fn merge(&self, other: &Self) -> Result<Self, IntervalError> {
        if self.overlaps(other) {
            Ok(Self {
                start: self.start.clone(),
                end: other.end.clone(),
            })
        } else {
            Err(IntervalError::NonOverlappingInterval)
        }
    }
}
