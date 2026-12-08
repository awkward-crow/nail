// examples/09_strings.rs: using the left-hand String after `+` moved it.
fn main() {
    let s3 = String::from("Hello");
    let s4 = String::from(", world");
    let s5 = s3 + &s4;
    println!("{s5}");
    println!("{s3}");
}
