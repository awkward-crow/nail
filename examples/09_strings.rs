fn main() {
    println!("=== &str vs String ===");

    // &str: a borrowed reference to a UTF-8 byte slice.
    //   - Can point to the binary (string literals) or into a String on the heap.
    //   - Immutable view; does not own the data.
    //
    // String: heap-allocated, growable, owned UTF-8 string.
    //   - Owns its buffer; can be mutated and appended to.
    //   - Derefs to &str, so functions accepting &str work with &String too.

    let literal: &'static str = "I'm a string literal in the binary";
    let owned: String = String::from("I'm heap-allocated");
    let slice: &str = &owned[0..3]; // borrow a slice of the String — no allocation

    println!("literal = {literal}");
    println!("owned   = {owned}");
    println!("slice   = {slice}");

    // &str cannot outlive the data it points to.
    // COMPILE ERROR[E0106]: missing lifetime specifier
    // fn bad() -> &str { &String::from("temp") }
    // ^ with no input reference, elision has nothing to tie the output to.
    //   (checked by tests/compile_fail/09_missing_lifetime.rs)
    //
    // "Fixing" that by writing `-> &'static str` just reveals the real problem:
    // COMPILE ERROR[E0515]: cannot return reference to temporary value
    // fn bad() -> &'static str { &String::from("temp") }
    // ^ the String is dropped when the function returns, so the &str would dangle.
    //   (checked by tests/compile_fail/09_return_ref_to_temporary.rs)

    // Fix: return an owned String, or accept and return &str from a parameter
    println!("greeting: {}", greet("world"));

    println!("\n=== Strings Are UTF-8, Not Arrays of Chars ===");

    // Rust strings are UTF-8 byte sequences.
    // .len() returns BYTE count. .chars().count() returns CHAR count.
    // These differ whenever non-ASCII characters are present.

    let ascii   = "hello";
    let accented = "héllo";   // 'é' is 2 bytes (U+00E9)
    let japanese = "日本語";   // each char is 3 bytes

    println!("\n  string   | bytes | chars");
    println!("  ---------|-------|------");
    println!("  {ascii:9}| {:5} | {}", ascii.len(),    ascii.chars().count());
    println!("  {accented:9}| {:5} | {}", accented.len(), accented.chars().count());
    println!("  {japanese:9}| {:5} | {}", japanese.len(), japanese.chars().count());

    println!("\n=== Byte Indexing Panics on Non-Char Boundaries ===");

    let s = "héllo";
    println!("s = \"{s}\"");
    println!("s[0..1] = \"{}\"  (safe: byte 0 is 'h')", &s[0..1]);

    // Byte 1 is the SECOND byte of 'é' — slicing there panics
    let panicked = std::panic::catch_unwind(|| {
        let _ = &s[1..2];
    });
    println!("s[1..2] panicked: {}  (byte 1 is mid-codepoint)", panicked.is_err());

    // Fix: use char-aware operations
    println!("s.chars().nth(1) = {:?}  (second char)", s.chars().nth(1));

    let chars: Vec<char> = s.chars().collect();
    println!("chars: {chars:?}");

    // char_indices gives you both byte offset and char
    println!("\nchar_indices of \"{japanese}\":");
    for (byte_offset, ch) in japanese.char_indices() {
        println!("  byte {byte_offset}: '{ch}'");
    }

    println!("\n=== String vs &str in Function Signatures ===");

    // Prefer &str as a parameter — it accepts both &str and &String (via deref coercion).
    // Use String as a parameter only when you need to take ownership.

    let s1: &str = "hello";
    let s2: String = String::from("hello");
    println!("accepts_str with &str:    {}", accepts_str(s1));
    println!("accepts_str with &String: {}", accepts_str(&s2)); // deref coercion

    println!("\n=== String Building ===");

    // Concatenation with + moves the left-hand String:
    let s3 = String::from("Hello");
    let s4 = String::from(", world");
    let s5 = s3 + &s4; // s3 is moved here; s4 is borrowed
    println!("concatenated: {s5}");
    // COMPILE ERROR[E0382]: borrow of moved value: `s3`
    // (checked by tests/compile_fail/09_use_after_plus.rs)
    // println!("{s3}");

    // format! is cleaner for multiple parts and doesn't consume anything:
    let a = String::from("tic");
    let b = String::from("tac");
    let c = String::from("toe");
    let game = format!("{a}-{b}-{c}");
    println!("format: {game}");
    println!("a, b, c still alive: {a} {b} {c}");
}

fn greet(name: &str) -> String {
    format!("hello, {name}")
}

fn accepts_str(s: &str) -> usize {
    s.len()
}
