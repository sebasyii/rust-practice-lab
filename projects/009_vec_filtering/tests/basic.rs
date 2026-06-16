use p009_vec_filtering::{evens, long_words, positive_sum};

#[test]
fn filters_numbers() {
    assert_eq!(evens(&[1, 2, 3, 4, 5]), vec![2, 4]);
    assert_eq!(positive_sum(&[-5, 2, 10]), 12);
}

#[test]
fn filters_borrowed_words() {
    let words = ["a", "rust", "borrow"];
    assert_eq!(long_words(&words, 4), vec!["rust", "borrow"]);
}
