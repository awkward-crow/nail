fn main() {
    println!("=== Shadowing ===");

    // Shadowing creates a NEW binding that hides the old one.
    // Unlike mutation, it can change the type, and the old value still exists
    // (it's just unreachable) until the shadow goes out of scope.

    let x = 5;
    let x = x + 1; // new x, shadows old x (which held 5)
    let x = x * 2; // new x again
    println!("x = {x}"); // 12

    // Useful pattern: parse user input without inventing a new name
    let input = "  42  ";
    let input = input.trim();          // &str → &str (trimmed), same name
    let input: i32 = input.parse().unwrap(); // &str → i32, same name
    println!("parsed input: {input}");

    // Shadowing is SCOPED — the outer binding comes back when the inner scope ends
    let y = "outer";
    {
        let y = 999;          // shadows y in this block only
        println!("inner y = {y}"); // 999
    }
    println!("outer y = {y}"); // "outer" — inner shadow is gone

    // This is different from mut: shadowing allows type changes, mut does not.
    // COMPILE ERROR[E0308]: mismatched types (expected integer, found `&str`)
    // (checked by tests/compile_fail/11_mut_cannot_change_type.rs)
    // let mut z = 5;
    // z = "hello";

    // But shadowing allows it:
    let z = 5;
    let z = z.to_string(); // i32 → String, same name
    println!("z as string: {z}");

    println!("\n=== #[derive] — What You Miss Without It ===");

    // Without derives, you can't print, compare, clone, or hash a type.
    let _a = NoDerives { x: 1 };

    // COMPILE ERROR[E0277]: `NoDerives` doesn't implement `Debug`
    // (checked by tests/compile_fail/11_missing_debug.rs)
    // println!("{:?}", _a);

    // COMPILE ERROR[E0369]: binary operation `==` cannot be applied to type `NoDerives`
    // (checked by tests/compile_fail/11_missing_partialeq.rs)
    // let _b = NoDerives { x: 1 };
    // let _same = _a == _b;
    // (`assert_eq!(_a, _b)` would also fail for missing `Debug`: it prints both values.)

    // With derives, all of this works:
    let p1 = Point { x: 3, y: 4 };
    let p2 = p1.clone();
    let p3 = Point { x: 0, y: 0 };

    println!("p1 = {p1:?}");
    println!("p1 == p2: {}", p1 == p2); // true
    println!("p1 == p3: {}", p1 == p3); // false

    // Hash is needed for HashMap keys; Ord/PartialOrd for sorting
    let mut points = vec![Point { x: 5, y: 1 }, Point { x: 2, y: 9 }];
    points.sort(); // requires Ord — derived above
    println!("sorted points: {points:?}");
}

#[allow(dead_code)] // `x` is never read: NoDerives only exists to lack derives
struct NoDerives { x: i32 }

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Point { x: i32, y: i32 }
