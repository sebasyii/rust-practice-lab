use std::collections::HashMap;

pub fn count_items<I, S>(items: I) -> HashMap<String, u32>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item.into()).or_insert(0) += 1;
    }
    counts
}

pub fn add_stock(
    inventory: &mut HashMap<String, u32>,
    item: impl Into<String>,
    amount: u32,
) {
    *inventory.entry(item.into()).or_insert(0) += amount;
}

pub fn most_stocked(inventory: &HashMap<String, u32>) -> Option<(String, u32)> {
    inventory
        .iter()
        .max_by_key(|(_, amount)| *amount)
        .map(|(item, amount)| (item.clone(), *amount))
}
