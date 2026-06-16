use std::time::Duration;

use tokio::sync::oneshot;

pub async fn run_until_shutdown(
    mut shutdown: oneshot::Receiver<()>,
    tick: Duration,
) -> usize {
    let mut interval = tokio::time::interval(tick);
    let mut ticks = 0;

    loop {
        tokio::select! {
            _ = interval.tick() => {
                ticks += 1;
            }
            _ = &mut shutdown => {
                return ticks;
            }
        }
    }
}
