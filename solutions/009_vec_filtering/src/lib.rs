pub fn evens(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .filter(|value| (**value).rem_euclid(2) == 0)
        .copied()
        .collect()
}

pub fn positive_sum(values: &[i32]) -> i32 {
    values.iter().filter(|value| **value > 0).sum()
}

pub fn long_words<'a>(words: &'a [&'a str], min_len: usize) -> Vec<&'a str> {
    words
        .iter()
        .filter(|word| word.len() >= min_len)
        .copied()
        .collect()
}
