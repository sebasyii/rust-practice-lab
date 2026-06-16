use std::time::Duration;

pub async fn wait_and_add(_left: u32, _right: u32, _delay: Duration) -> u32 {
    todo!("wait asynchronously, then add")
}

pub async fn collect_after_delays(_items: Vec<(Duration, String)>) -> Vec<String> {
    todo!("collect items after their delays")
}
