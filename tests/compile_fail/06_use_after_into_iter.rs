// examples/06_iterators.rs: using a Vec after `.into_iter()` consumed it.
fn main() {
    let v3 = vec![10, 20, 30];
    for x in v3.into_iter() {
        print!("{x} ");
    }
    println!("{v3:?}");
}
