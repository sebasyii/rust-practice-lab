use p005_option_basics::{discounted_cents, first_even, last_char};

#[test]
fn finds_optional_values() {
    assert_eq!(first_even(&[1, 3, 8, 10]), Some(8));
    assert_eq!(first_even(&[1, 3, 5]), None);
    assert_eq!(last_char("rust"), Some('t'));
    assert_eq!(last_char(""), None);
}

#[test]
fn applies_safe_discount_fallbacks() {
    assert_eq!(discounted_cents(1000, Some(25)), 750);
    assert_eq!(discounted_cents(1000, None), 1000);
    assert_eq!(discounted_cents(1000, Some(150)), 0);
}
