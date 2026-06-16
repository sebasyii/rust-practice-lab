use p017_trait_formatter::{format_all, Formatter, PrefixFormatter, UppercaseFormatter};

#[test]
fn formats_with_trait_implementations() {
    let uppercase = UppercaseFormatter;
    assert_eq!(uppercase.format("rust"), "RUST");

    let prefixed = PrefixFormatter::new("item:");
    assert_eq!(prefixed.format("42"), "item:42");
}

#[test]
fn formats_many_values() {
    let formatter = PrefixFormatter::new("#");
    assert_eq!(
        format_all(&formatter, &["a", "b"]),
        vec!["#a".to_string(), "#b".to_string()]
    );
}
