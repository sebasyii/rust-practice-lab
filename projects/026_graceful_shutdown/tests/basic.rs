use std::time::Duration;

use p026_graceful_shutdown::run_until_shutdown;
use tokio::sync::oneshot;

#[tokio::test]
async fn exits_after_shutdown_signal() {
    let (sender, receiver) = oneshot::channel();
    let worker = tokio::spawn(run_until_shutdown(receiver, Duration::from_millis(5)));

    tokio::time::sleep(Duration::from_millis(12)).await;
    sender.send(()).expect("send shutdown");
    let ticks = worker.await.expect("worker task");
    assert!(ticks >= 1);
}
