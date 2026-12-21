use num_traits::Num;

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
pub fn lcm<T: Num + Copy>(a: T, b: T) -> T {
    a / gcd(a, b) * b
}

pub trait StrExt {
    fn iter_signed(&self) -> impl Iterator<Item = i64> + '_;
    fn iter_unsigned(&self) -> impl Iterator<Item = u64> + '_;
}

impl StrExt for str {
    #[inline]
    fn iter_signed(&self) -> impl Iterator<Item = i64> + '_ {
        let bytes = self.as_bytes();
        let mut i = 0;

        std::iter::from_fn(move || {
            loop {
                while i < bytes.len() && !bytes[i].is_ascii_digit() && bytes[i] != b'-' {
                    i += 1;
                }
                if i >= bytes.len() {
                    return None;
                }

                let neg = if bytes[i] == b'-' {
                    i += 1;
                    if i >= bytes.len() || !bytes[i].is_ascii_digit() {
                        continue;
                    }
                    true
                } else {
                    false
                };

                let mut val = 0i64;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    val = val * 10 + (bytes[i] - b'0') as i64;
                    i += 1;
                }

                return Some(if neg { -val } else { val });
            }
        })
    }

    #[inline]
    fn iter_unsigned(&self) -> impl Iterator<Item = u64> + '_ {
        let bytes = self.as_bytes();
        let mut i = 0;

        std::iter::from_fn(move || {
            while i < bytes.len() && !bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i >= bytes.len() {
                return None;
            }

            let mut val = 0u64;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                val = val * 10 + (bytes[i] - b'0') as u64;
                i += 1;
            }

            Some(val)
        })
    }
}
