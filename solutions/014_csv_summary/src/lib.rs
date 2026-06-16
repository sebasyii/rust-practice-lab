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

pub fn summarize_reader<R: Read>(reader: R) -> Result<Summary, csv::Error> {
    let mut csv_reader = csv::Reader::from_reader(reader);
    let mut count = 0;
    let mut total = 0.0;

    for record in csv_reader.deserialize::<Record>() {
        let record = record?;
        count += 1;
        total += record.amount;
    }

    let average = if count == 0 {
        0.0
    } else {
        total / count as f64
    };

    Ok(Summary {
        count,
        total,
        average,
    })
}
