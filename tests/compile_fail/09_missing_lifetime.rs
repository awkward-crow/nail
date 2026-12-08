// examples/09_strings.rs: returning `&str` from a function with no input reference.
fn bad() -> &str {
    &String::from("temp")
}

fn main() {
    println!("{}", bad());
}
