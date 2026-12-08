fn main() {
    println!("=== 'static: Bound vs Duration ===");

    // Misconception: 'static means "lives for the whole program duration."
    // Reality: 'static as a BOUND means "contains no non-static references"
    //          — i.e., the value could live forever IF kept alive.
    //          It doesn't mean the value IS kept alive forever.

    // &'static str — a string literal embedded in the binary. Truly lives forever.
    let literal: &'static str = "I'm baked into the binary";
    println!("{literal}");

    // String satisfies the 'static BOUND even though it gets dropped normally.
    // Why? Because String owns its data — it holds no borrowed references.
    let owned = String::from("I'll be dropped at the end of main");
    needs_static(&owned); // works! String: 'static
    println!("owned still here: {owned}");

    // A struct with a reference inside does NOT satisfy 'static,
    // because it contains a borrowed reference that may dangle.
    #[allow(dead_code)] // `s` is never read: Wrapper only exists to hold a borrow
    struct Wrapper<'a> {
        s: &'a str,
    }

    let text = String::from("hello");
    let _w = Wrapper { s: &text };

    // COMPILE ERROR[E0597]: `text` does not live long enough
    // (the 'static bound forces the borrow of `text` to be 'static;
    //  checked by tests/compile_fail/03_wrapper_not_static.rs)
    // needs_static(&_w);

    println!("\n=== Why 'static Matters: Threads ===");

    // std::thread::spawn requires the closure to be 'static,
    // because the thread may outlive the scope that spawned it.
    // Any references captured by the closure would need to outlive the thread.

    let data = String::from("owned — satisfies 'static");
    // `move` transfers ownership into the closure; the closure becomes 'static
    let handle = std::thread::spawn(move || {
        println!("thread: {data}");
    });
    handle.join().unwrap();

    // Without `move`, the closure borrows `data` — not 'static — and won't compile:
    // COMPILE ERROR[E0373]: closure may outlive the current function, but it borrows `data`
    // (checked by tests/compile_fail/03_spawn_without_move.rs)
    // let handle = std::thread::spawn(|| println!("{data}"));

    println!("\n=== Lifetime Elision ===");

    // Rust infers lifetimes in common patterns so you don't have to annotate them.
    // These two signatures are equivalent:
    //   fn first_word(s: &str) -> &str
    //   fn first_word<'a>(s: &'a str) -> &'a str
    //
    // The returned &str borrows from the input — that's the elision rule.

    let sentence = String::from("hello world");
    let word = first_word(&sentence);
    println!("first word: {word}");

    // When the function takes multiple inputs, elision may not apply.
    // You'd need explicit lifetimes to tell Rust which input the output borrows from:
    let s1 = String::from("long string");
    let result;
    {
        let s2 = String::from("xyz");
        result = longest(&s1, &s2);
        println!("longest: {result}");
    } // s2 dropped here — result can't be used after this
}

fn needs_static<T: 'static>(_val: &T) {
    println!("  value satisfies 'static bound");
}

fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
