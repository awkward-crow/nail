// examples/03_lifetimes.rs: thread::spawn with a closure that borrows a local.
fn main() {
    let data = String::from("owned");
    let handle = std::thread::spawn(|| println!("{data}"));
    handle.join().unwrap();
}
