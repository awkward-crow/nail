fn main() {
    println!("=== Closure Capture Mode Is Inferred ===");

    // The compiler picks the least restrictive capture mode automatically:
    //   &T   if the closure only reads the value
    //   &mut T if the closure mutates it
    //   T    (move) if the closure consumes it
    //
    // You can override with `move` to force ownership transfer.

    let s = String::from("hello");

    // Compiler infers capture-by-reference: closure only reads `s`
    let print_s = || println!("s = {s}");
    print_s();
    print_s(); // fine to call multiple times — s is still borrowed
    println!("s after closure: {s}"); // still accessible

    // COMPILE ERROR: closure may outlive the function, but s doesn't
    // std::thread::spawn(|| println!("{s}")).join().unwrap();
    // ^ s is borrowed, but the thread might outlive this stack frame

    // Fix: `move` forces the closure to take ownership
    let s2 = String::from("world");
    std::thread::spawn(move || println!("thread sees: {s2}"))
        .join()
        .unwrap();
    // s2 is moved — cannot use it here anymore

    println!("\n=== Fn, FnMut, FnOnce ===");

    // Fn — only reads captured values. Can be called any number of times.
    let x = 10;
    let add_x = |n: i32| n + x;
    println!("Fn add_x(5) = {}", add_x(5));
    println!("Fn add_x(3) = {}", add_x(3)); // callable again

    // FnMut — mutates captured values. Callable multiple times, but caller needs &mut.
    let mut count = 0;
    let mut bump = || {
        count += 1;
        count
    };
    println!("FnMut bump: {}", bump());
    println!("FnMut bump: {}", bump());
    drop(bump); // release the &mut borrow on count
    println!("count after two bumps: {count}");

    // FnOnce — MOVES OUT OF a captured value. Can only be called once.
    let name = String::from("Alice");
    let consume = move || {
        // `name` is moved out of the closure here — making this FnOnce
        let n = name;
        println!("consumed: {n}");
    };
    consume();
    // COMPILE ERROR: cannot move out of `consume` — already consumed
    // consume();

    println!("\n=== Trait Hierarchy ===");

    // Every Fn is also FnMut and FnOnce.
    // Every FnMut is also FnOnce.
    // A parameter of FnOnce accepts any closure.
    // A parameter of FnMut accepts Fn and FnMut.
    // A parameter of Fn accepts only Fn.

    // Demonstration:
    call_fn(|| println!("  called via Fn bound"));
    call_fn_mut(|| println!("  called via FnMut bound (twice)"));
    call_fn_once(|| println!("  called via FnOnce bound"));

    println!("\n=== Returning Closures ===");

    let adder = make_adder(7);
    println!("make_adder(7)(3) = {}", adder(3));

    // Can't use `impl Fn` when returning different closure types from branches:
    // COMPILE ERROR: if/else arms have different types
    // fn pick(flag: bool) -> impl Fn(i32) -> i32 {
    //     if flag { |x| x + 1 } else { |x| x * 2 }
    // }
    // Fix: use Box<dyn Fn(...)>
    let f = pick(true);
    println!("pick(true)(5) = {}", f(5));
    let f = pick(false);
    println!("pick(false)(5) = {}", f(5));
}

fn call_fn<F: Fn()>(f: F) { f(); }
fn call_fn_mut<F: FnMut()>(mut f: F) { f(); f(); }
fn call_fn_once<F: FnOnce()>(f: F) { f(); }

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn pick(flag: bool) -> Box<dyn Fn(i32) -> i32> {
    if flag { Box::new(|x| x + 1) } else { Box::new(|x| x * 2) }
}
