use p013_mini_grep::search;

#[test]
fn searches_case_sensitively() {
    let contents = "Rust:\nsafe, fast, productive.\nPick three.";
    assert_eq!(
        search("duct", contents, true),
        vec!["safe, fast, productive."]
    );
    assert!(search("rust", contents, true).is_empty());
}

#[test]
fn searches_case_insensitively() {
    let contents = "Rust:\nsafe, fast, productive.";
    assert_eq!(search("rust", contents, false), vec!["Rust:"]);
}
