use std::collections::HashMap;

use p010_hashmap_inventory::{add_stock, count_items, most_stocked};

#[test]
fn counts_items() {
    let counts = count_items(["apple", "pear", "apple"]);
    assert_eq!(counts.get("apple"), Some(&2));
    assert_eq!(counts.get("pear"), Some(&1));
}

#[test]
fn updates_and_finds_stock() {
    let mut inventory = HashMap::new();
    add_stock(&mut inventory, "bolts", 5);
    add_stock(&mut inventory, "bolts", 7);
    add_stock(&mut inventory, "nuts", 4);

    assert_eq!(inventory.get("bolts"), Some(&12));
    assert_eq!(most_stocked(&inventory), Some(("bolts".to_string(), 12)));
}
