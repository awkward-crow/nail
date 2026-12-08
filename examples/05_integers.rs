fn main() {
    println!("=== Integer Overflow ===");

    // In DEBUG builds: overflow panics at runtime.
    // In RELEASE builds: overflow wraps silently (two's complement).
    // Neither behaviour is what you usually want — use explicit methods.

    let panicked = std::panic::catch_unwind(|| {
        // black_box hides the value from the compiler so it can't detect the
        // overflow at compile time — we want to demonstrate the runtime panic.
        let x: u8 = std::hint::black_box(255);
        x + 1
    });
    match panicked {
        Err(_) => println!("u8(255) + 1 panicked in debug build (expected)"),
        Ok(v) => println!("u8(255) + 1 = {v}  ← you're in a release build; it wrapped"),
    }

    // Explicit arithmetic — always correct regardless of build mode:
    let x: u8 = 255;
    println!("wrapping_add(1)   = {}", x.wrapping_add(1));   // 0     — wrap
    println!("saturating_add(1) = {}", x.saturating_add(1)); // 255   — clamp
    println!("checked_add(1)    = {:?}", x.checked_add(1));  // None  — signal
    let (val, overflowed) = x.overflowing_add(1);
    println!("overflowing_add(1)= ({val}, overflow={overflowed})"); // (0, true)

    println!("\n=== `as` Truncates Silently ===");

    // `as` casts NEVER error or panic — they truncate bits or saturate for floats.

    let big: u32 = 300;
    let small = big as u8;          // 300 % 256 = 44
    println!("300u32 as u8  = {small}  (expected 44)");

    let neg: i32 = -1;
    let wrap = neg as u32;          // -1 interpreted as u32 = 2^32 - 1
    println!("-1i32 as u32  = {wrap}  (expected {})", u32::MAX);

    let f: f64 = 1.9;
    let trunc = f as i32;           // truncates toward zero, no rounding
    println!("1.9f64 as i32 = {trunc}  (truncates, not rounds — expected 1)");

    let huge: f64 = 1e40;           // larger than u64::MAX
    let sat = huge as u64;
    println!("1e40f64 as u64 = {sat}  (saturates to u64::MAX = {})", u64::MAX);

    let nan = f64::NAN;
    let nan_cast = nan as u32;
    println!("NaN as u32    = {nan_cast}  (always 0)");

    println!("\n=== usize Is Platform-Dependent ===");

    let bytes = std::mem::size_of::<usize>();
    println!("size_of::<usize>() = {bytes} bytes = {} bits", bytes * 8);

    // Arithmetic between usize and u64 requires an explicit cast
    let idx: usize = 5;
    let val: u64 = 100;
    // COMPILE ERROR[E0277]: cannot add `u64` to `usize` (plus E0308 mismatched types)
    // (checked by tests/compile_fail/05_usize_plus_u64.rs)
    // let _sum = idx + val;
    let sum = idx as u64 + val;
    println!("idx as u64 + val = {sum}");

    // On 32-bit targets, usize is 32 bits — a usize cannot represent all u64 values.
    // Cast usize → u64 is always safe; u64 → usize can truncate on 32-bit.
    println!("u64::MAX as usize = {}", u64::MAX as usize); // truncates on 32-bit!
}
