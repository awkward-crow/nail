// examples/02_borrowing.rs: a &mut borrow while a shared borrow is still live.
fn main() {
    let mut v = vec![1, 2, 3];
    let r1 = &v;
    let r2 = &mut v;
    println!("{r1:?} {r2:?}");
}
