use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    pub region: String,
    pub amount: u32,
}

impl Sale {
    pub fn new(region: impl Into<String>, amount: u32) -> Self {
        Self {
            region: region.into(),
            amount,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report {
    pub count: usize,
    pub total: u32,
    pub average: f64,
    pub high_value_count: usize,
}

pub fn build_report(sales: &[Sale], high_value_threshold: u32) -> Report {
    let count = sales.len();
    let total = sales.iter().map(|sale| sale.amount).sum();
    let average = if count == 0 {
        0.0
    } else {
        f64::from(total) / count as f64
    };
    let high_value_count = sales
        .iter()
        .filter(|sale| sale.amount >= high_value_threshold)
        .count();

    Report {
        count,
        total,
        average,
        high_value_count,
    }
}

pub fn region_totals(sales: &[Sale]) -> HashMap<String, u32> {
    let mut totals = HashMap::new();
    for sale in sales {
        *totals.entry(sale.region.clone()).or_insert(0) += sale.amount;
    }
    totals
}
