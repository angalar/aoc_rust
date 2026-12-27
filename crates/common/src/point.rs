use num_traits::{AsPrimitive, Float, Num, Signed, ToPrimitive};
use std::fmt::Display;
use std::iter::FusedIterator;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Point2<T> {
    pub x: T,
    pub y: T,
}

impl<T> Point2<T> {
    #[inline]
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Signed + Copy + PartialOrd + AsPrimitive<T>> Point2<T> {
    #[inline]
    pub fn unit_north() -> Self {
        Self::new(T::zero(), -T::one())
    }
    #[inline]
    pub fn unit_south() -> Self {
        Self::new(T::zero(), T::one())
    }
    #[inline]
    pub fn unit_east() -> Self {
        Self::new(T::one(), T::zero())
    }
    #[inline]
    pub fn unit_west() -> Self {
        Self::new(-T::one(), T::zero())
    }
    #[inline]
    pub fn clockwise(self) -> Self {
        Self::new(-self.y, self.x)
    }
    #[inline]
    pub fn counter_clockwise(self) -> Self {
        Self::new(self.y, -self.x)
    }
    #[inline]
    pub fn north(self) -> Self {
        self + Self::unit_north()
    }
    #[inline]
    pub fn south(self) -> Self {
        self + Self::unit_south()
    }
    #[inline]
    pub fn east(self) -> Self {
        self + Self::unit_east()
    }
    #[inline]
    pub fn west(self) -> Self {
        self + Self::unit_west()
    }
    #[inline]
    pub fn manhattan_distance(self, other: Self) -> T {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
    #[inline]
    pub fn neighbors4(self) -> [Self; 4] {
        [self.north(), self.south(), self.east(), self.west()]
    }
    #[inline]
    pub fn neighbors4_in_bounds(self, x: usize, y: usize) -> impl IntoIterator<Item = Self>
    where
        usize: AsPrimitive<T>,
    {
        self.neighbors4().into_iter().filter(move |&p| {
            p.x >= T::zero() && p.x < x.as_() && p.y >= T::zero() && p.y < y.as_()
        })
    }
    #[inline]
    pub fn neighbors8(self) -> [Self; 8] {
        [
            self.north(),
            self.south(),
            self.east(),
            self.west(),
            self.north().east(),
            self.north().west(),
            self.south().east(),
            self.south().west(),
        ]
    }
    #[inline]
    pub fn neighbors8_in_bounds(self, x: usize, y: usize) -> impl IntoIterator<Item = Self>
    where
        usize: AsPrimitive<T>,
    {
        self.neighbors8().into_iter().filter(move |&p| {
            p.x >= T::zero() && p.x < x.as_() && p.y >= T::zero() && p.y < y.as_()
        })
    }
}

impl<T: Num + Copy + PartialOrd + AddAssign + ToPrimitive> Point2<T> {
    #[inline]
    pub fn iter_2d(max_x: T, max_y: T) -> Point2DIter<T> {
        Point2DIter::new(max_x, max_y)
    }
}

impl<T: Float> Point2<T> {
    #[inline]
    pub fn euclidean_distance(self, other: Self) -> T {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

impl<T> From<(T, T)> for Point2<T> {
    #[inline]
    fn from((x, y): (T, T)) -> Self {
        Self::new(x, y)
    }
}

impl<T> From<Point2<T>> for (T, T) {
    #[inline]
    fn from(point: Point2<T>) -> Self {
        (point.x, point.y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Point3<T> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T> Point3<T> {
    #[inline]
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
}

impl<T: Signed + Copy + PartialOrd> Point3<T> {
    #[inline]
    pub fn manhattan_distance(self, other: Self) -> T {
        (self.x - other.x).abs() + (self.y - other.y).abs() + (self.z - other.z).abs()
    }
    #[inline]
    pub fn unit_north() -> Self {
        Self::new(T::zero(), -T::one(), T::zero())
    }
    #[inline]
    pub fn unit_south() -> Self {
        Self::new(T::zero(), T::one(), T::zero())
    }
    #[inline]
    pub fn unit_east() -> Self {
        Self::new(T::one(), T::zero(), T::zero())
    }
    #[inline]
    pub fn unit_west() -> Self {
        Self::new(-T::one(), T::zero(), T::zero())
    }
    #[inline]
    pub fn unit_up() -> Self {
        Self::new(T::zero(), T::zero(), -T::one())
    }
    #[inline]
    pub fn unit_down() -> Self {
        Self::new(T::zero(), T::zero(), T::one())
    }
    #[inline]
    pub fn north(self) -> Self {
        self + Self::unit_north()
    }
    #[inline]
    pub fn south(self) -> Self {
        self + Self::unit_south()
    }
    #[inline]
    pub fn east(self) -> Self {
        self + Self::unit_east()
    }
    #[inline]
    pub fn west(self) -> Self {
        self + Self::unit_west()
    }
    #[inline]
    pub fn up(self) -> Self {
        self + Self::unit_up()
    }
    #[inline]
    pub fn down(self) -> Self {
        self + Self::unit_down()
    }
    #[inline]
    pub fn neighbors6(self) -> [Self; 6] {
        [
            self.north(),
            self.south(),
            self.east(),
            self.west(),
            self.up(),
            self.down(),
        ]
    }
    #[inline]
    pub fn neighbors6_in_bounds(self, x: T, y: T, z: T) -> impl IntoIterator<Item = Self> {
        self.neighbors6().into_iter().filter(move |&p| {
            p.x >= T::zero()
                && p.x < x
                && p.y >= T::zero()
                && p.y < y
                && p.z >= T::zero()
                && p.z < z
        })
    }
}

impl<T: Float> Point3<T> {
    #[inline]
    pub fn euclidean_distance(self, other: Self) -> T {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

impl<T> From<(T, T, T)> for Point3<T> {
    #[inline]
    fn from((x, y, z): (T, T, T)) -> Self {
        Self::new(x, y, z)
    }
}

impl<T> From<Point3<T>> for (T, T, T) {
    #[inline]
    fn from(point: Point3<T>) -> Self {
        (point.x, point.y, point.z)
    }
}

macro_rules! impl_point_ops {
    ($name:ident { $($field:ident),+ }) => {
        impl<T: Add<Output = T>> Add for $name<T> {
            type Output = Self;

            #[inline]
            fn add(self, rhs: Self) -> Self {
                Self { $($field: self.$field + rhs.$field),+ }
            }
        }

        impl<T: AddAssign> AddAssign for $name<T> {
            #[inline]
            fn add_assign(&mut self, rhs: Self) {
                $(self.$field += rhs.$field;)+
            }
        }

        impl<T: Sub<Output = T>> Sub for $name<T> {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: Self) -> Self {
                Self { $($field: self.$field - rhs.$field),+ }
            }
        }

        impl<T: SubAssign> SubAssign for $name<T> {
            #[inline]
            fn sub_assign(&mut self, rhs: Self) {
                $(self.$field -= rhs.$field;)+
            }
        }

        impl<T: Mul<Output = T> + Copy> Mul<T> for $name<T> {
            type Output = Self;

            #[inline]
            fn mul(self, rhs: T) -> Self {
                Self { $($field: self.$field * rhs),+ }
            }
        }

        impl<T: MulAssign + Copy> MulAssign<T> for $name<T> {
            #[inline]
            fn mul_assign(&mut self, rhs: T) {
                $(self.$field *= rhs;)+
            }
        }

        impl<T: Div<Output = T> + Copy> Div<T> for $name<T> {
            type Output = Self;

            #[inline]
            fn div(self, rhs: T) -> Self {
                Self { $($field: self.$field / rhs),+ }
            }
        }

        impl<T: DivAssign + Copy> DivAssign<T> for $name<T> {
            #[inline]
            fn div_assign(&mut self, rhs: T) {
                $(self.$field /= rhs;)+
            }
        }

        impl<T: Neg<Output = T>> Neg for $name<T> {
            type Output = Self;

            #[inline]
            fn neg(self) -> Self {
                Self { $($field: -self.$field),+ }
            }
        }
    }
}

impl<T: Display> Display for Point2<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("(")?;
        self.x.fmt(f)?;
        f.write_str(", ")?;
        self.y.fmt(f)?;
        f.write_str(")")
    }
}

impl<T: Display> Display for Point3<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("(")?;
        self.x.fmt(f)?;
        f.write_str(", ")?;
        self.y.fmt(f)?;
        f.write_str(", ")?;
        self.z.fmt(f)?;
        f.write_str(")")
    }
}

impl_point_ops!(Point2 { x, y });
impl_point_ops!(Point3 { x, y, z });

pub type Point = Point2<i16>;
pub type PointF = Point2<f32>;
pub type Point3D = Point3<i16>;
pub type Point3DF = Point3<f32>;

#[derive(Debug, Clone, Copy)]
pub struct Point2DIter<T: Num + Copy + PartialOrd + AddAssign> {
    current_x: T,
    current_y: T,
    max_x: T,
    max_y: T,
}

impl<T: Num + Copy + PartialOrd + AddAssign + ToPrimitive> Point2DIter<T> {
    #[inline]
    pub fn new(max_x: T, max_y: T) -> Self {
        let zero = T::zero();
        let start_y = if max_x <= zero { max_y } else { zero };
        Self {
            current_x: zero,
            current_y: start_y,
            max_x,
            max_y,
        }
    }
}

impl<T: Num + Copy + PartialOrd + AddAssign + ToPrimitive> Iterator for Point2DIter<T> {
    type Item = Point2<T>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.current_y >= self.max_y {
            return None;
        }

        let point = Point2::new(self.current_x, self.current_y);
        self.current_x += T::one();
        if self.current_x >= self.max_x {
            self.current_x = T::zero();
            self.current_y += T::one();
        }
        Some(point)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.current_y >= self.max_y {
            return (0, Some(0));
        }

        let Some(width) = self.max_x.to_usize() else {
            return (0, None);
        };
        let Some(rem_x) = (self.max_x - self.current_x).to_usize() else {
            return (0, None);
        };
        let Some(rem_rows) = (self.max_y - self.current_y - T::one()).to_usize() else {
            return (0, None);
        };

        match rem_rows
            .checked_mul(width)
            .and_then(|r| r.checked_add(rem_x))
        {
            Some(exact) => (exact, Some(exact)),
            None => (usize::MAX, None),
        }
    }
}

impl<T: Num + Copy + PartialOrd + AddAssign + ToPrimitive> FusedIterator for Point2DIter<T> {}
