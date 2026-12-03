use std::array;
use std::ops::Add;

pub fn add<T: Add<Output = T> + Copy, const N: usize>(a: [T; N], b: [T; N]) -> [T; N] {
    array::from_fn(|i| a[i] + b[i])
}
