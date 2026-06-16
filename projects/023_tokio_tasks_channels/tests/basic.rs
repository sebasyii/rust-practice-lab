use p023_tokio_tasks_channels::{collect_messages, sum_with_channel};

#[tokio::test]
async fn sums_numbers_sent_over_channel() {
    assert_eq!(sum_with_channel(vec![1, 2, 3, 4]).await, 10);
}

#[tokio::test]
async fn collects_messages_in_send_order() {
    let messages = vec!["a".to_string(), "b".to_string()];
    assert_eq!(
        collect_messages(messages).await,
        vec!["a".to_string(), "b".to_string()]
    );
}
