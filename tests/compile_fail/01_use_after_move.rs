// examples/01_ownership.rs: using a String after it was moved.
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
    println!("{s1}");
    println!("{s2}");
}
