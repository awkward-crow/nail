// examples/04_closures.rs: calling an FnOnce closure a second time.
fn main() {
    let name = String::from("Alice");
    let consume = move || {
        let n = name;
        println!("consumed: {n}");
    };
    consume();
    consume();
}
