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
    // COMPILE ERROR: can't change type via mutation
    // let mut z = 5;
    // z = "hello"; // mismatched types

    // But shadowing allows it:
    let z = 5;
    let z = z.to_string(); // i32 → String, same name
    println!("z as string: {z}");

    println!("\n=== #[derive] — What You Miss Without It ===");

    // Without derives, you can't print, compare, clone, or hash a type.
    let _a = NoDerives { x: 1 };

    // COMPILE ERROR: `NoDerives` doesn't implement `Debug`
    // println!("{:?}", _a);

    // COMPILE ERROR: `NoDerives` doesn't implement `PartialEq`
    // let _b = NoDerives { x: 1 };
    // assert_eq!(_a, _b);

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

    println!("\n=== impl Trait vs dyn Trait ===");

    // impl Trait in return position: static dispatch.
    //   - The compiler monomorphizes: generates a separate copy per concrete type.
    //   - No runtime overhead. One concrete type per call site.
    let adder = make_adder(10);
    println!("impl Trait: make_adder(10)(5) = {}", adder(5));

    // dyn Trait: dynamic dispatch via vtable.
    //   - A single function that works with any type at runtime.
    //   - Slight indirection cost per call.
    let adder: Box<dyn Fn(i32) -> i32> = make_adder_boxed(10);
    println!("dyn Trait:  make_adder(10)(5) = {}", adder(5));

    // Key limitation of impl Trait: all branches must return the SAME concrete type.
    // COMPILE ERROR: closures are different types even if they have the same signature
    // fn either(flag: bool) -> impl Fn(i32) -> i32 {
    //     if flag { |x| x + 1 } else { |x| x * 2 }
    // }
    //
    // Fix: return Box<dyn Fn(...)> instead
    let f = pick(true);
    println!("pick(true)(5)  = {}", f(5)); // 6

    let f = pick(false);
    println!("pick(false)(5) = {}", f(5)); // 10

    println!("\n=== Sizing ===");
    println!("size of &i32             = {} bytes", std::mem::size_of::<&i32>());
    println!("size of Box<dyn Fn(i32)> = {} bytes", std::mem::size_of::<Box<dyn Fn(i32) -> i32>>());
    // Box<dyn Fn> is a fat pointer: (data ptr, vtable ptr) = 2 × pointer size
}

struct NoDerives { x: i32 }

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Point { x: i32, y: i32 }

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_adder_boxed(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + n)
}

fn pick(flag: bool) -> Box<dyn Fn(i32) -> i32> {
    if flag { Box::new(|x| x + 1) } else { Box::new(|x| x * 2) }
}
