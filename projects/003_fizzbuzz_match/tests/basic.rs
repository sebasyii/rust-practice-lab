use p003_fizzbuzz_match::{fizzbuzz, fizzbuzz_range};

#[test]
fn classifies_single_values() {
    assert_eq!(fizzbuzz(1), "1");
    assert_eq!(fizzbuzz(3), "Fizz");
    assert_eq!(fizzbuzz(5), "Buzz");
    assert_eq!(fizzbuzz(15), "FizzBuzz");
}

#[test]
fn builds_inclusive_ranges() {
    assert_eq!(
        fizzbuzz_range(14, 16),
        vec!["14".to_string(), "FizzBuzz".to_string(), "16".to_string()]
    );
    assert!(fizzbuzz_range(5, 4).is_empty());
}
