use std::fmt::Display;
use std::ops::{Index, IndexMut};

use crate::Point;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

pub struct GridEnumerate<'a, T> {
    iter: std::slice::Iter<'a, T>,
    width: usize,
    x: usize,
    y: usize,
}

impl<T> Grid<T> {
    pub fn from_data(width: usize, height: usize, data: Vec<T>) -> Self {
        assert_eq!(
            width * height,
            data.len(),
            "Data length does not match grid dimensions"
        );
        Self {
            width,
            height,
            data,
        }
    }
    pub fn map_from_str(s: &str, f: impl Fn(char) -> T) -> Self {
        let mut lines = s.lines().filter(|line| !line.is_empty());
        let first = lines.next().expect("Input string is empty");
        let width = first.chars().count();
        let mut data = Vec::with_capacity(width * width);

        for c in first.chars() {
            data.push(f(c));
        }
        for line in lines {
            let mut count = 0;
            for c in line.chars() {
                data.push(f(c));
                count += 1;
            }
            assert_eq!(count, width, "Line length does not match first line length");
        }

        let height = data.len() / width;

        Self {
            width,
            height,
            data,
        }
    }

    #[inline]
    pub fn width(&self) -> usize {
        self.width
    }

    #[inline]
    pub fn height(&self) -> usize {
        self.height
    }

    #[inline]
    pub fn is_in_bounds(&self, point: Point) -> bool {
        (point.x as usize) < self.width && (point.y as usize) < self.height
    }

    #[inline]
    fn idx(&self, point: Point) -> Option<usize> {
        if self.is_in_bounds(point) {
            Some(point.y as usize * self.width + point.x as usize)
        } else {
            None
        }
    }

    #[inline]
    pub fn get(&self, point: Point) -> Option<&T> {
        self.idx(point)
            .map(|idx| unsafe { self.data.get_unchecked(idx) })
    }

    #[inline]
    pub fn get_mut(&mut self, point: Point) -> Option<&mut T> {
        self.idx(point)
            .map(|idx| unsafe { self.data.get_unchecked_mut(idx) })
    }

    #[inline]
    pub fn row(&self, y: usize) -> Option<&[T]> {
        if y < self.height {
            let start = y * self.width;
            let end = start + self.width;
            Some(&self.data[start..end])
        } else {
            None
        }
    }

    #[inline]
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.data.iter()
    }

    #[inline]
    pub fn enumerate(&self) -> GridEnumerate<'_, T> {
        GridEnumerate {
            iter: self.data.iter(),
            width: self.width,
            x: 0,
            y: 0,
        }
    }
    #[inline]
    pub fn points(&self) -> impl Iterator<Item = Point> + 'static {
        Point::iter_2d(self.width as i16, self.height as i16)
    }
}

impl<T: Copy> Grid<T> {
    #[inline]
    pub fn new(width: usize, height: usize, default: T) -> Self {
        Self {
            width,
            height,
            data: vec![default; width * height],
        }
    }

    #[inline]
    pub fn fill(&mut self, default: T) {
        self.data.fill(default);
    }

    #[inline]
    pub fn get_or(&self, point: Point, default: T) -> T {
        self.get(point).copied().unwrap_or(default)
    }
}

impl<T: PartialEq> Grid<T> {
    pub fn find(&self, elem: &T) -> Option<Point> {
        self.enumerate().find(|&(_, v)| v == elem).map(|(p, _)| p)
    }

    pub fn find_all<'a>(&'a self, elem: &'a T) -> impl Iterator<Item = Point> + 'a {
        self.enumerate()
            .filter(move |&(_, v)| v == elem)
            .map(|(p, _)| p)
    }
}

impl<'a, T> Iterator for GridEnumerate<'a, T> {
    type Item = (Point, &'a T);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let val = self.iter.next()?;
        let pos = Point::new(self.x as i16, self.y as i16);
        self.x += 1;
        if self.x >= self.width {
            self.x = 0;
            self.y += 1;
        }
        Some((pos, val))
    }
}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
        assert!(
            x < self.width && y < self.height,
            "Index out of bounds: ({x}, {y})"
        );
        unsafe { self.data.get_unchecked(y * self.width + x) }
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
        assert!(
            x < self.width && y < self.height,
            "Index out of bounds: ({x}, {y})"
        );
        unsafe { self.data.get_unchecked_mut(y * self.width + x) }
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, point: Point) -> &Self::Output {
        let i = self
            .idx(point)
            .unwrap_or_else(|| panic!("Index out of bounds: ({}, {})", point.x, point.y));
        unsafe { self.data.get_unchecked(i) }
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, point: Point) -> &mut Self::Output {
        let i = self
            .idx(point)
            .unwrap_or_else(|| panic!("Index out of bounds: ({}, {})", point.x, point.y));
        unsafe { self.data.get_unchecked_mut(i) }
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for item in self.row(y).unwrap_or(&[]) {
                write!(f, "{item}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
