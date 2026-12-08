use std::time::{Duration, Instant};

#[tokio::main]
async fn main() {
    println!("=== Async Futures Are Lazy ===");

    // Calling an async fn returns a Future — it does NOT run the function.
    // Nothing happens until the future is polled (driven by an executor).

    println!("calling say_hello() — nothing runs yet");
    let future = say_hello(); // Future created; function body has NOT run

    println!("now awaiting it:");
    future.await; // NOW the body runs

    println!("\n=== Sequential .await Runs Tasks One at a Time ===");

    let start = Instant::now();
    slow_task("A", 80).await; // waits ~80ms
    slow_task("B", 80).await; // then waits another ~80ms
    println!("sequential: {:?}  (~160ms expected)", start.elapsed());

    println!("\n=== tokio::join! Runs Tasks Concurrently ===");

    let start = Instant::now();
    tokio::join!(
        slow_task("C", 80),
        slow_task("D", 80),
    );
    println!("concurrent: {:?}  (~80ms expected)", start.elapsed());

    println!("\n=== tokio::spawn for True Parallelism ===");

    // tokio::spawn sends a task to the thread pool — it starts running immediately.
    // The spawned task is 'static + Send: it must own its data (no borrowed refs).
    let data = String::from("hello from spawned task");
    let handle = tokio::spawn(async move {
        // `move` captures `data` by value — future is now 'static + Send
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("  spawned: {data}");
    });
    println!("doing other work while task runs...");
    handle.await.unwrap();

    println!("\n=== Rc Is Not Send — Won't Compile in spawn ===");

    // COMPILE ERROR (no error code): future cannot be sent between threads safely
    // (checked by tests/compile_fail/10_rc_in_spawn.rs)
    // use std::rc::Rc;
    // let rc = Rc::new(42);
    // tokio::spawn(async move {
    //     println!("{rc}"); // captured `Rc<i32>` is not `Send`
    // });
    //
    // Fix: use Arc instead of Rc for shared ownership across tasks.
    let arc = std::sync::Arc::new(42);
    let arc2 = arc.clone();
    tokio::spawn(async move {
        println!("  arc value: {}", arc2);
    }).await.unwrap();

    println!("\n=== Non-Send Type Held Across .await ===");

    // Holding a non-Send type across an .await point makes the whole future non-Send.
    // This is a compile-time check, not a runtime one.
    //
    // The async fn itself compiles; the error appears where `Send` is required:
    // COMPILE ERROR (no error code): future cannot be sent between threads safely
    // (checked by tests/compile_fail/10_rc_across_await.rs)
    // async fn holds_rc_across_await() {
    //     let rc = std::rc::Rc::new(42);
    //     tokio::time::sleep(Duration::ZERO).await; // rc is held across this point
    //     println!("{rc}");
    // }
    // tokio::spawn(holds_rc_across_await()); // ERROR: not Send
    //
    // Fix: drop non-Send values before the .await, or use a block to scope them:
    async fn scoped_non_send() {
        {
            let rc = std::rc::Rc::new(42);
            println!("  rc before await: {rc}");
        } // rc dropped here — no longer held across the await
        tokio::time::sleep(Duration::ZERO).await;
        println!("  after await — rc is gone");
    }
    scoped_non_send().await; // fine to run locally (not spawned)

    println!("\n=== Never Use std::thread::sleep in Async Code ===");

    // std::thread::sleep BLOCKS the OS thread — starving all other tasks on that thread.
    // Always use tokio::time::sleep (yields control to the executor).

    // BAD (blocks):
    // std::thread::sleep(Duration::from_millis(100));

    // GOOD (yields):
    tokio::time::sleep(Duration::from_millis(1)).await;
    println!("slept with tokio::time::sleep (executor stayed responsive)");
}

async fn say_hello() {
    println!("  say_hello() is running now");
}

async fn slow_task(name: &str, ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    println!("  task {name} done");
}
