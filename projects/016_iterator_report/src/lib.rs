use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    pub region: String,
    pub amount: u32,
}

impl Sale {
    pub fn new(_region: impl Into<String>, _amount: u32) -> Self {
        todo!("construct a sale record")
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report {
    pub count: usize,
    pub total: u32,
    pub average: f64,
    pub high_value_count: usize,
}

pub fn build_report(_sales: &[Sale], _high_value_threshold: u32) -> Report {
    todo!("build the sales summary report")
}

pub fn region_totals(_sales: &[Sale]) -> HashMap<String, u32> {
    todo!("aggregate total sales by region")
}
