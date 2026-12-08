fn main() {
    println!("=== Move Semantics ===");

    let s1 = String::from("hello");
    let s2 = s1; // s1 is MOVED into s2

    // COMPILE ERROR[E0382]: borrow of moved value: `s1`
    // (checked by tests/compile_fail/01_use_after_move.rs)
    // println!("{s1}");

    println!("s2 = {s2}  (s1 was moved into s2; s1 is gone)");

    // Fix: clone if you need both
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3 = {s3}, s4 = {s4}  (clone makes an independent copy)");

    // Copy types (integers, booleans, char, tuples of Copy types) never move
    let x: i32 = 42;
    let y = x;
    println!("x = {x}, y = {y}  (i32 is Copy — assignment copies, not moves)");

    // Move also happens on function call
    let s5 = String::from("moved into fn");
    takes_ownership(s5);
    // COMPILE ERROR[E0382]: borrow of moved value: `s5`
    // (checked by tests/compile_fail/01_moved_into_fn.rs)
    // println!("{s5}");

    println!("\n=== Partial Moves ===");

    struct Pair {
        a: String,
        b: String,
    }

    let p = Pair {
        a: String::from("alpha"),
        b: String::from("beta"),
    };

    // Move one field out of a struct
    let a = p.a;

    // After a partial move, the whole struct is unusable,
    // but the unmoved fields can still be used individually:
    println!("a = {a}, p.b = {}  (p.b is still accessible)", p.b);

    // COMPILE ERROR[E0382]: use of partially moved value: `p`
    // (checked by tests/compile_fail/01_partial_move.rs)
    // let _whole = p;

    // Fix: destructure both fields at once, or clone before moving
    let p2 = Pair {
        a: String::from("alpha"),
        b: String::from("beta"),
    };
    let Pair { a: a2, b: b2 } = p2; // both fields moved in one step
    println!("a2 = {a2}, b2 = {b2}  (destructured cleanly)");
}

fn takes_ownership(s: String) {
    println!("  fn received: {s}");
} // s is dropped here
