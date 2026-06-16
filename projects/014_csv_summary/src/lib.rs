use std::io::Read;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Record {
    pub category: String,
    pub amount: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub total: f64,
    pub average: f64,
}

pub fn summarize_reader<R: Read>(_reader: R) -> Result<Summary, csv::Error> {
    todo!("parse CSV records and summarize amount values")
}
