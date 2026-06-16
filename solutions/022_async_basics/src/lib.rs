use std::time::Duration;

pub async fn wait_and_add(left: u32, right: u32, delay: Duration) -> u32 {
    tokio::time::sleep(delay).await;
    left + right
}

pub async fn collect_after_delays(items: Vec<(Duration, String)>) -> Vec<String> {
    let mut output = Vec::with_capacity(items.len());
    for (delay, item) in items {
        tokio::time::sleep(delay).await;
        output.push(item);
    }
    output
}
