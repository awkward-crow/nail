fn main() {
    println!("=== &mut Exclusivity ===");

    // Rust enforces: at any point, you may have EITHER
    //   - any number of shared (&) references, OR
    //   - exactly one exclusive (&mut) reference
    // Never both at the same time.

    let mut v = vec![1, 2, 3];

    // COMPILE ERROR: cannot borrow `v` as mutable because it is also borrowed as immutable
    // let r1 = &v;
    // let r2 = &mut v;
    // println!("{r1:?} {r2:?}");

    // Fix: use borrows in non-overlapping spans
    {
        let r1 = &v;
        println!("shared ref: {r1:?}");
    } // r1 dropped here — exclusive borrow is now allowed

    {
        let r2 = &mut v;
        r2.push(4);
    }
    println!("after push: {v:?}");

    // NLL (Non-Lexical Lifetimes): borrows end at last USE, not end of block.
    // This compiles because r ends before the mutable borrow:
    let mut s = String::from("hello");
    let r = &s;
    println!("r = {r}"); // last use of r
    // r is no longer live after this line, so mutation is fine:
    s.push_str(" world");
    println!("s = {s}");

    println!("\n=== Drop Order ===");

    // Locals drop in REVERSE declaration order (LIFO).
    {
        let _a = PrintOnDrop("a");
        let _b = PrintOnDrop("b");
        let _c = PrintOnDrop("c");
        println!("scope ending — will drop c, b, a:");
    }

    println!("\n=== Temporary Lifetime Gotcha ===");

    // A temporary created in a `let` binding drops at the END OF THE STATEMENT.
    // This means you cannot borrow a temporary and hold the reference past the `;`.

    // COMPILE ERROR: temporary value dropped while borrowed
    // let s: &str = &String::from("temporary");
    // println!("{s}");

    // Fix: give the owned value a name so its lifetime spans the borrow
    let owned = String::from("not temporary");
    let s: &str = &owned;
    println!("s = {s}  (owned lives long enough)");

    // But in some expressions, temporaries are extended to the enclosing statement:
    // This works because the temporary is promoted to the let binding's scope:
    let words = "hello world".split_whitespace().collect::<Vec<_>>();
    println!("words = {words:?}");
}

struct PrintOnDrop(&'static str);

impl Drop for PrintOnDrop {
    fn drop(&mut self) {
        println!("  dropped: {}", self.0);
    }
}
