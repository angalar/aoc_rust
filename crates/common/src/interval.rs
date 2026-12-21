use num_traits::{PrimInt, Signed};
use std::fmt::Display;
use std::ops::{
    Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, RangeInclusive, Sub, SubAssign,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interval<T: PrimInt> {
    start: T,
    end: T,
}

impl<T: PrimInt> Interval<T> {
    #[inline]
    pub fn new(start: T, end: T) -> Self {
        debug_assert!(
            start <= end,
            "Interval start must be less than or equal to end"
        );
        Interval { start, end }
    }
    #[inline]
    pub fn singleton(value: T) -> Self {
        Interval {
            start: value,
            end: value,
        }
    }
    #[inline]
    pub fn full() -> Self {
        Interval {
            start: T::min_value(),
            end: T::max_value(),
        }
    }
    #[inline]
    pub fn at_most(max: T) -> Self {
        Interval {
            start: T::min_value(),
            end: max,
        }
    }
    #[inline]
    pub fn at_least(min: T) -> Self {
        Interval {
            start: min,
            end: T::max_value(),
        }
    }
    #[inline]
    pub fn length(&self) -> T {
        self.end - self.start + T::one()
    }
    #[inline]
    pub fn start(&self) -> T {
        self.start
    }
    #[inline]
    pub fn end(&self) -> T {
        self.end
    }
    #[inline]
    pub fn is_singleton(&self) -> bool {
        self.start == self.end
    }
    #[inline]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.end >= other.start && self.start <= other.end
    }
    #[inline]
    pub fn can_union(&self, other: &Self) -> bool {
        self.start <= other.end.saturating_add(T::one())
            && other.start <= self.end.saturating_add(T::one())
    }
    #[inline]
    pub fn contains(&self, value: T) -> bool {
        self.start <= value && value <= self.end
    }
    #[inline]
    pub fn contains_interval(&self, other: &Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }
    #[inline]
    pub fn union(&self, other: &Self) -> Option<Self> {
        if self.can_union(other) {
            Some(Interval {
                start: self.start.min(other.start),
                end: self.end.max(other.end),
            })
        } else {
            None
        }
    }
    #[inline]
    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);
        if start <= end {
            Some(Interval { start, end })
        } else {
            None
        }
    }
    #[inline]
    pub fn split(&self, value: T) -> Option<(Self, Self)> {
        if self.contains(value) && self.end != value {
            Some((
                Interval {
                    start: self.start,
                    end: value,
                },
                Interval {
                    start: value.saturating_add(T::one()),
                    end: self.end,
                },
            ))
        } else {
            None
        }
    }
    pub fn difference(&self, other: &Self) -> (Option<Self>, Option<Self>) {
        if !self.overlaps(other) {
            return (Some(*self), None);
        }
        let left = if self.start < other.start {
            Some(Interval {
                start: self.start,
                end: other.start - T::one(),
            })
        } else {
            None
        };

        let right = if self.end > other.end {
            Some(Interval {
                start: other.end + T::one(),
                end: self.end,
            })
        } else {
            None
        };

        match (left, right) {
            (None, None) => (None, None),
            (Some(_), None) => (left, None),
            (None, Some(_)) => (right, None),
            (Some(_), Some(_)) => (left, right),
        }
    }
    #[inline]
    pub fn to_range_inclusive(&self) -> RangeInclusive<T> {
        self.start..=self.end
    }
    pub fn simplify(intervals: &mut Vec<Self>) {
        if intervals.is_empty() {
            return;
        }
        intervals.sort_unstable();
        let mut write_idx = 0;

        for read_idx in 1..intervals.len() {
            let current = intervals[read_idx];

            if let Some(merged) = intervals[write_idx].union(&current) {
                intervals[write_idx] = merged;
            } else {
                write_idx += 1;
                intervals[write_idx] = current;
            }
        }

        intervals.truncate(write_idx + 1);
    }
}

impl<T: PrimInt> Add<T> for Interval<T> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: T) -> Self::Output {
        Interval {
            start: self.start + rhs,
            end: self.end + rhs,
        }
    }
}

impl<T: PrimInt> AddAssign<T> for Interval<T> {
    #[inline]
    fn add_assign(&mut self, rhs: T) {
        *self = *self + rhs;
    }
}

impl<T: PrimInt> Sub<T> for Interval<T> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: T) -> Self::Output {
        Interval {
            start: self.start - rhs,
            end: self.end - rhs,
        }
    }
}

impl<T: PrimInt> SubAssign<T> for Interval<T> {
    #[inline]
    fn sub_assign(&mut self, rhs: T) {
        *self = *self - rhs;
    }
}

impl<T: PrimInt> Mul<T> for Interval<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        let (start, end) = if rhs < T::zero() {
            (self.end * rhs, self.start * rhs)
        } else {
            (self.start * rhs, self.end * rhs)
        };

        Interval { start, end }
    }
}

impl<T: PrimInt> MulAssign<T> for Interval<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        *self = *self * rhs;
    }
}

impl<T: PrimInt> Div<T> for Interval<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        let (start, end) = if rhs < T::zero() {
            (self.end / rhs, self.start / rhs)
        } else {
            (self.start / rhs, self.end / rhs)
        };

        Interval { start, end }
    }
}

impl<T: PrimInt> DivAssign<T> for Interval<T> {
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        *self = *self / rhs;
    }
}

impl<T: PrimInt + Signed> Neg for Interval<T> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Interval {
            start: -self.end,
            end: -self.start,
        }
    }
}

impl<T: PrimInt + Display> Display for Interval<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}, {}]", self.start, self.end)
    }
}
