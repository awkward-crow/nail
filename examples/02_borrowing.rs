fn main() {
    println!("=== &mut Exclusivity ===");

    // Rust enforces: at any point, you may have EITHER
    //   - any number of shared (&) references, OR
    //   - exactly one exclusive (&mut) reference
    // Never both at the same time.

    let mut v = vec![1, 2, 3];

    // COMPILE ERROR[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
    // (checked by tests/compile_fail/02_shared_and_mut_borrow.rs)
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

    // A temporary normally drops at the END OF THE STATEMENT that created it.
    //
    // Exception — temporary lifetime extension: when `&temp` is the direct
    // initializer of a `let`, the temporary lives as long as the binding.
    // So this compiles, even though it looks like it shouldn't:
    let s: &str = &String::from("extended temporary");
    println!("s = {s}  (temporary was extended to the binding's scope)");

    // Extension does NOT apply when the borrow comes from a method call on the
    // temporary — the String is freed at the `;` and `s` would dangle.
    // COMPILE ERROR[E0716]: temporary value dropped while borrowed
    // (checked by tests/compile_fail/02_temporary_dropped.rs)
    // let s: &str = String::from("temporary").as_str();
    // println!("{s}");

    // Fix: give the owned value a name so its lifetime spans the borrow
    let owned = String::from("not temporary");
    let s: &str = owned.as_str();
    println!("s = {s}  (owned lives long enough)");
}

struct PrintOnDrop(&'static str);

impl Drop for PrintOnDrop {
    fn drop(&mut self) {
        println!("  dropped: {}", self.0);
    }
}
