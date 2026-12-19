use num_traits::Num;
use std::ops::Neg;

pub fn gcd<T: Num + Copy>(mut a: T, mut b: T) -> T {
    while b != T::zero() {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

pub fn lcm<T: Num + Copy>(a: T, b: T) -> T {
    a / gcd(a, b) * b
}

pub fn extract_nums<T>(s: &str) -> impl Iterator<Item = T> + '_
where
    T: Num + Copy + Neg<Output = T> + From<u8>,
{
    let bytes = s.as_bytes();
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

            let mut val = T::zero();
            let ten = T::from(10);
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                val = val * ten + T::from(bytes[i] - b'0');
                i += 1;
            }
            return Some(if neg { -val } else { val });
        }
    })
}
