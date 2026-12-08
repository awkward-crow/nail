// examples/10_async.rs: moving an Rc into a tokio::spawn task.
use std::rc::Rc;

#[tokio::main]
async fn main() {
    let rc = Rc::new(42);
    tokio::spawn(async move {
        println!("{rc}");
    })
    .await
    .unwrap();
}
