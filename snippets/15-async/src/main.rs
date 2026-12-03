use std::time::Duration;
use tokio::time::sleep;

async fn work(name: &str, ms: u64) {
    sleep(Duration::from_millis(ms)).await;
    println!("{name} finished");
}

#[tokio::main]
async fn main() {
    let _lazy = work("lazy", 10); // a future nobody awaits: it never runs
    tokio::join!(work("slow", 80), work("fast", 20));
    println!("done");
}
