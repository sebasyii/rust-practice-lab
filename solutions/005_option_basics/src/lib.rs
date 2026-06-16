pub fn first_even(values: &[i32]) -> Option<i32> {
    values
        .iter()
        .find(|value| (**value).rem_euclid(2) == 0)
        .copied()
}

pub fn last_char(input: &str) -> Option<char> {
    input.chars().last()
}

pub fn discounted_cents(cents: u32, discount_percent: Option<u8>) -> u32 {
    let percent = match discount_percent {
        Some(value) => value.min(100),
        None => 0,
    };

    cents.saturating_mul(100 - u32::from(percent)) / 100
}
