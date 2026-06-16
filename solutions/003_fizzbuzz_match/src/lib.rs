pub fn fizzbuzz(value: u32) -> String {
    match (value.is_multiple_of(3), value.is_multiple_of(5)) {
        (true, true) => "FizzBuzz".to_string(),
        (true, false) => "Fizz".to_string(),
        (false, true) => "Buzz".to_string(),
        (false, false) => value.to_string(),
    }
}

pub fn fizzbuzz_range(start: u32, end: u32) -> Vec<String> {
    if start > end {
        return Vec::new();
    }

    (start..=end).map(fizzbuzz).collect()
}
