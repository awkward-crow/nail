// examples/01_ownership.rs: using a struct after moving one of its fields out.
struct Pair {
    a: String,
    b: String,
}

fn main() {
    let p = Pair {
        a: String::from("alpha"),
        b: String::from("beta"),
    };
    let a = p.a;
    println!("{a} {}", p.b);
    let _whole = p;
}
