use std::collections::HashMap;
use std::hash::Hash;

pub fn frequencies<T: Eq + Hash + Copy>(values: &[T]) -> HashMap<T, usize> {
    let mut counts = HashMap::new();

    for &value in values {
        *counts.entry(value).or_default() += 1;
    }

    counts
}
