use std::time::Duration;

use p022_async_basics::{collect_after_delays, wait_and_add};

#[tokio::test]
async fn waits_and_adds() {
    assert_eq!(wait_and_add(2, 3, Duration::from_millis(1)).await, 5);
}

#[tokio::test]
async fn collects_in_order() {
    let items = vec![
        (Duration::from_millis(1), "first".to_string()),
        (Duration::from_millis(1), "second".to_string()),
    ];
    assert_eq!(
        collect_after_delays(items).await,
        vec!["first".to_string(), "second".to_string()]
    );
}
