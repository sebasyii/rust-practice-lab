use p016_iterator_report::{build_report, region_totals, Sale};

#[test]
fn builds_summary_report() {
    let sales = [
        Sale::new("east", 100),
        Sale::new("west", 50),
        Sale::new("east", 150),
    ];
    let report = build_report(&sales, 100);
    assert_eq!(report.count, 3);
    assert_eq!(report.total, 300);
    assert_eq!(report.high_value_count, 2);
    assert!((report.average - 100.0).abs() < f64::EPSILON);
}

#[test]
fn aggregates_by_region() {
    let sales = [Sale::new("east", 100), Sale::new("east", 25)];
    let totals = region_totals(&sales);
    assert_eq!(totals.get("east"), Some(&125));
}
