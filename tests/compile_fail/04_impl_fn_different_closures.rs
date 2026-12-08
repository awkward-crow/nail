// examples/04_closures.rs: returning one of two capturing closures as `impl Fn`.
fn pick(flag: bool, n: i32) -> impl Fn(i32) -> i32 {
    if flag { move |x| x + n } else { move |x| x * n }
}

fn main() {
    println!("{}", pick(true, 2)(5));
}
