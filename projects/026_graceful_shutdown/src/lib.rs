use std::time::Duration;

use tokio::sync::oneshot;

pub async fn run_until_shutdown(_shutdown: oneshot::Receiver<()>, _tick: Duration) -> usize {
    todo!("tick until the shutdown signal arrives")
}
