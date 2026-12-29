use num_traits::{Euclid, Num};

#[inline]
pub fn gcd<T: Num + Copy>(mut a: T, mut b: T) -> T {
    while b != T::zero() {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

#[inline]
pub fn extended_gcd<T: Num + Copy>(mut a: T, mut b: T) -> (T, T, T) {
    let (mut x0, mut x1) = (T::one(), T::zero());
    let (mut y0, mut y1) = (T::zero(), T::one());

    while b != T::zero() {
        let q = a / b;
        let r = a % b;

        a = b;
        b = r;

        let x_temp = x1;
        x1 = x0 - q * x1;
        x0 = x_temp;

        let y_temp = y1;
        y1 = y0 - q * y1;
        y0 = y_temp;
    }

    (a, x0, y0)
}

#[inline]
pub fn mod_inverse<T: Num + Copy + Euclid>(a: T, m: T) -> Option<T> {
    let (g, x, _) = extended_gcd(a, m);
    if g != T::one() {
        None
    } else {
        Some(x.rem_euclid(&m))
    }
}

#[inline]
pub fn lcm<T: Num + Copy>(a: T, b: T) -> T {
    a / gcd(a, b) * b
}

#[derive(Debug, Clone)]
pub struct SignedIter<'a> {
    bytes: &'a [u8],
    index: usize,
}

impl<'a> SignedIter<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        SignedIter { bytes, index: 0 }
    }
}

impl<'a> Iterator for SignedIter<'a> {
    type Item = i64;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            while self.index < self.bytes.len()
                && !self.bytes[self.index].is_ascii_digit()
                && self.bytes[self.index] != b'-'
            {
                self.index += 1;
            }
            if self.index >= self.bytes.len() {
                return None;
            }

            let neg = if self.bytes[self.index] == b'-' {
                self.index += 1;
                if self.index >= self.bytes.len() || !self.bytes[self.index].is_ascii_digit() {
                    continue;
                }
                true
            } else {
                false
            };

            let mut val = 0i64;
            while self.index < self.bytes.len() && self.bytes[self.index].is_ascii_digit() {
                val = val * 10 + (self.bytes[self.index] - b'0') as i64;
                self.index += 1;
            }

            return Some(if neg { -val } else { val });
        }
    }
}

#[derive(Debug, Clone)]
pub struct UnsignedIter<'a> {
    bytes: &'a [u8],
    index: usize,
}

impl<'a> UnsignedIter<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        UnsignedIter { bytes, index: 0 }
    }
}

impl<'a> Iterator for UnsignedIter<'a> {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.bytes.len() && !self.bytes[self.index].is_ascii_digit() {
            self.index += 1;
        }
        if self.index >= self.bytes.len() {
            return None;
        }

        let mut val = 0u64;
        while self.index < self.bytes.len() && self.bytes[self.index].is_ascii_digit() {
            val = val * 10 + (self.bytes[self.index] - b'0') as u64;
            self.index += 1;
        }

        Some(val)
    }
}

pub trait StrExt {
    fn iter_signed(&self) -> SignedIter<'_>;
    fn iter_unsigned(&self) -> UnsignedIter<'_>;
    fn blocks_signed(&self, start: u8, end: u8) -> impl Iterator<Item = SignedIter<'_>> + '_;
    fn blocks_unsigned(&self, start: u8, end: u8) -> impl Iterator<Item = UnsignedIter<'_>> + '_;
}

impl StrExt for str {
    #[inline]
    fn iter_signed(&self) -> SignedIter<'_> {
        SignedIter::new(self.as_bytes())
    }

    #[inline]
    fn iter_unsigned(&self) -> UnsignedIter<'_> {
        UnsignedIter::new(self.as_bytes())
    }

    #[inline]
    fn blocks_signed(&self, start: u8, end: u8) -> impl Iterator<Item = SignedIter<'_>> + '_ {
        blocks_with(self, start, end, SignedIter::new)
    }

    #[inline]
    fn blocks_unsigned(&self, start: u8, end: u8) -> impl Iterator<Item = UnsignedIter<'_>> + '_ {
        blocks_with(self, start, end, UnsignedIter::new)
    }
}

#[inline]
fn blocks_with<'a, T, F>(
    s: &'a str,
    start: u8,
    end: u8,
    mut make: F,
) -> impl Iterator<Item = T> + 'a
where
    F: FnMut(&'a [u8]) -> T + 'a,
{
    let bytes = s.as_bytes();
    let mut cursor = 0;
    std::iter::from_fn(move || {
        let start_index = bytes
            .get(cursor..)?
            .iter()
            .position(|&b| b == start)
            .map(|s| s + cursor + 1)?;
        let end_index = bytes
            .get(start_index..)?
            .iter()
            .position(|&b| b == end)
            .map(|e| e + start_index)?;
        let block = &bytes[start_index..end_index];
        cursor = end_index + 1;

        Some(make(block))
    })
}
