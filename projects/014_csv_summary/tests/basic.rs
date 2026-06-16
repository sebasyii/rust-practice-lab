use p014_csv_summary::{summarize_reader, Summary};

#[test]
fn summarizes_csv_amounts() {
    let csv = "category,amount\nbooks,10.5\nfood,4.5\n";
    let summary = summarize_reader(csv.as_bytes()).expect("valid csv");
    assert_eq!(summary.count, 2);
    assert!((summary.total - 15.0).abs() < f64::EPSILON);
    assert!((summary.average - 7.5).abs() < f64::EPSILON);
}

#[test]
fn handles_empty_csv() {
    let summary = summarize_reader("category,amount\n".as_bytes()).expect("valid csv");
    assert_eq!(
        summary,
        Summary {
            count: 0,
            total: 0.0,
            average: 0.0
        }
    );
}
