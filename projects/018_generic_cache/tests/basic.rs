use p018_generic_cache::Cache;

#[test]
fn stores_and_reads_values() {
    let mut cache = Cache::new();
    assert!(cache.is_empty());
    assert_eq!(cache.insert("answer", 42), None);
    assert_eq!(cache.get(&"answer"), Some(&42));
    assert_eq!(cache.len(), 1);
}

#[test]
fn lazily_inserts_values() {
    let mut cache = Cache::new();
    let first = cache.get_or_insert_with("key", || "value".to_string());
    assert_eq!(first, "value");
    let second = cache.get_or_insert_with("key", || "other".to_string());
    assert_eq!(second, "value");
}
