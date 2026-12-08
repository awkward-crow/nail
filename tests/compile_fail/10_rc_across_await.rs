// examples/10_async.rs: an Rc held across an .await makes the future non-Send.
use std::time::Duration;

async fn holds_rc_across_await() {
    let rc = std::rc::Rc::new(42);
    tokio::time::sleep(Duration::ZERO).await;
    println!("{rc}");
}

#[tokio::main]
async fn main() {
    tokio::spawn(holds_rc_across_await()).await.unwrap();
}
