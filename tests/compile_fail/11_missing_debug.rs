// examples/11_misc.rs: `{:?}` on a type without #[derive(Debug)].
struct NoDerives {
    x: i32,
}

fn main() {
    let a = NoDerives { x: 1 };
    println!("{}", a.x);
    println!("{:?}", a);
}
