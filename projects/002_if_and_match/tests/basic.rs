use p002_if_and_match::{classify_number, grade, is_even, weekday_name};

#[test]
fn checks_evenness() {
    assert!(is_even(12));
    assert!(!is_even(-3));
}

#[test]
fn grades_scores() {
    assert_eq!(grade(95), "A");
    assert_eq!(grade(80), "B");
    assert_eq!(grade(59), "F");
}

#[test]
fn classifies_numbers_and_weekdays() {
    assert_eq!(classify_number(-1), "negative");
    assert_eq!(classify_number(0), "zero");
    assert_eq!(classify_number(42), "positive");
    assert_eq!(weekday_name(5), Some("Friday"));
    assert_eq!(weekday_name(9), None);
}
