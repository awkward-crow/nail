// examples/03_lifetimes.rs: a struct borrowing a local does not satisfy `T: 'static`.
fn needs_static<T: 'static>(_val: &T) {}

struct Wrapper<'a> {
    s: &'a str,
}

fn main() {
    let text = String::from("hello");
    let w = Wrapper { s: &text };
    needs_static(&w);
}
