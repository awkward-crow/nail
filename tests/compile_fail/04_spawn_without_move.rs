// examples/04_closures.rs: a non-`move` closure passed to thread::spawn borrows `s`.
fn main() {
    let s = String::from("hello");
    std::thread::spawn(|| println!("{s}")).join().unwrap();
}
