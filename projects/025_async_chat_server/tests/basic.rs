use p025_async_chat_server::ChatHub;

#[tokio::test]
async fn broadcasts_messages_to_subscribers() {
    let hub = ChatHub::new(16);
    let mut first = hub.subscribe();
    let mut second = hub.subscribe();

    hub.send("ada", "hello").expect("send message");

    assert_eq!(first.recv().await.expect("first").text, "hello");
    assert_eq!(second.recv().await.expect("second").user, "ada");
}
