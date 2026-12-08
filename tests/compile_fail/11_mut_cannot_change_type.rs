// examples/11_misc.rs: assigning a value of a different type to a `mut` binding.
fn main() {
    let mut z = 5;
    z = "hello";
    println!("{z}");
}
