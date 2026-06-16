use p004_string_lengths::{byte_lengths, is_blank, longest};

#[test]
fn measures_byte_lengths() {
    assert_eq!(byte_lengths(&["rust", "", "ace"]), vec![4, 0, 3]);
}

#[test]
fn finds_longest_borrowed_word() {
    let words = ["red", "green", "blue"];
    assert_eq!(longest(&words), Some("green"));
    assert_eq!(longest(&[]), None);
}

#[test]
fn detects_blank_strings() {
    assert!(is_blank(" \n\t"));
    assert!(!is_blank(" rust "));
}
