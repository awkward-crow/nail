// examples/09_strings.rs: returning a reference to a String created in the function.
fn bad() -> &'static str {
    &String::from("temp")
}

fn main() {
    println!("{}", bad());
}
