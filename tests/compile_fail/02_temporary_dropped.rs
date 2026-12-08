// examples/02_borrowing.rs: borrowing from a method call on a temporary in a `let`.
fn main() {
    let s: &str = String::from("temporary").as_str();
    println!("{s}");
}
