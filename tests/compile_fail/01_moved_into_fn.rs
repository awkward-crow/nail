// examples/01_ownership.rs: using a String after passing it to a function by value.
fn takes_ownership(s: String) {
    println!("{s}");
}

fn main() {
    let s5 = String::from("moved into fn");
    takes_ownership(s5);
    println!("{s5}");
}
