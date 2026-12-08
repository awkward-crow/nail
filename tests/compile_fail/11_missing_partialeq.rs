// examples/11_misc.rs: `==` on a type without #[derive(PartialEq)].
struct NoDerives {
    x: i32,
}

fn main() {
    let a = NoDerives { x: 1 };
    let b = NoDerives { x: 1 };
    println!("{} {}", a.x, b.x);
    let _same = a == b;
}
