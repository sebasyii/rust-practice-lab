use p001_variables_and_functions::{add, double, increase, ordered_pair};

#[test]
fn adds_and_doubles_numbers() {
    assert_eq!(add(2, 3), 5);
    assert_eq!(double(-4), -8);
}

#[test]
fn returns_ordered_pairs() {
    assert_eq!(ordered_pair(9, 2), (2, 9));
    assert_eq!(ordered_pair(4, 4), (4, 4));
}

#[test]
fn mutates_through_reference() {
    let mut value = 10;
    increase(&mut value, 7);
    assert_eq!(value, 17);
}
