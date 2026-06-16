use std::collections::HashMap;

pub fn count_items<I, S>(_items: I) -> HashMap<String, u32>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    todo!("count each item")
}

pub fn add_stock(_inventory: &mut HashMap<String, u32>, _item: impl Into<String>, _amount: u32) {
    todo!("add stock for one item")
}

pub fn most_stocked(_inventory: &HashMap<String, u32>) -> Option<(String, u32)> {
    todo!("return the item with the highest stock")
}
