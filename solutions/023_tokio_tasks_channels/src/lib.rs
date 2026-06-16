use tokio::sync::mpsc;

pub async fn sum_with_channel(numbers: Vec<u32>) -> u32 {
    let (sender, mut receiver) = mpsc::channel(16);

    let producer = tokio::spawn(async move {
        for number in numbers {
            if sender.send(number).await.is_err() {
                break;
            }
        }
    });

    let mut total = 0;
    while let Some(number) = receiver.recv().await {
        total += number;
    }

    let _ = producer.await;
    total
}

pub async fn collect_messages(messages: Vec<String>) -> Vec<String> {
    let (sender, mut receiver) = mpsc::channel(16);
    let producer = tokio::spawn(async move {
        for message in messages {
            if sender.send(message).await.is_err() {
                break;
            }
        }
    });

    let mut collected = Vec::new();
    while let Some(message) = receiver.recv().await {
        collected.push(message);
    }

    let _ = producer.await;
    collected
}
