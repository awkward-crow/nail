# nail

A runnable reference for Rust gotchas. Each example covers one area where Rust
surprises people — broken patterns are shown in `// COMPILE ERROR:` comments
alongside working fixes, with runtime output that makes the behaviour visible.

```sh
cargo run --example 01_ownership
cargo run --example 02_borrowing
```

## Contents

1. [Ownership and Move Semantics](#01--ownership-and-move-semantics)
2. [Borrowing, &mut Exclusivity, and Drop Order](#02--borrowing-mut-exclusivity-and-drop-order)
3. [Lifetimes and `'static`](#03--lifetimes-and-static)
4. [Closures: Capture Mode and Fn Traits](#04--closures-capture-mode-and-fn-traits)
5. [Integer Overflow, `as` Truncation, and `usize`](#05--integer-overflow-as-truncation-and-usize)
6. [Iterators: Variants and Laziness](#06--iterators-variants-and-laziness)
7. [Option and Result: Conversions and `?`](#07--option-and-result-conversions-and-)
8. [Trait Objects: `dyn Trait` and Dyn Compatibility](#08--trait-objects-dyn-trait-and-dyn-compatibility)
9. [Strings: `&str` vs `String` and UTF-8 Indexing](#09--strings-str-vs-string-and-utf-8-indexing)
10. [Async: Lazy Futures, Sequential Await, and Send](#10--async-lazy-futures-sequential-await-and-send)
11. [Shadowing, `#[derive]`, and `impl` vs `dyn`](#11--shadowing-derive-and-impl-vs-dyn)

---

## 01 — Ownership and Move Semantics

Non-`Copy` types move on assignment, function call, and return. After a move,
the original binding is gone.

```rust
let s1 = String::from("hello");
let s2 = s1;          // s1 is moved
// println!("{s1}");  // COMPILE ERROR[E0382]: borrow of moved value: `s1`
```

Fix: `.clone()` if you need both, or restructure so one binding owns the value.

`Copy` types (integers, `bool`, `char`, fixed-size tuples of `Copy` types)
never move — they are copied bitwise.

```rust
let x: i32 = 42;
let y = x;
println!("{x} {y}"); // both fine
```

**Partial moves** happen when you move a single field out of a struct. The struct
as a whole becomes unusable, but the remaining fields are still accessible
individually.

```rust
let p = Pair { a: String::from("alpha"), b: String::from("beta") };
let a = p.a;          // partial move
println!("{}", p.b);  // OK — p.b is still there
// let _whole = p;     // COMPILE ERROR[E0382]: use of partially moved value
```

Fix: destructure the whole struct at once, or `.clone()` the field before
moving.

---

## 02 — Borrowing, &mut Exclusivity, and Drop Order

Rust enforces one rule at all times: you may have *either* any number of shared
`&` references *or* exactly one exclusive `&mut` reference — never both
simultaneously.

```rust
let r1 = &v;
let r2 = &mut v;      // COMPILE ERROR[E0502] while r1 is live
println!("{r1:?} {r2:?}");
```

Fix: let one borrow end before the other begins. Under Non-Lexical Lifetimes
(NLL), a borrow ends at its last *use*, not at the end of its block, so this
compiles:

```rust
let r = &s;
println!("{r}"); // last use of r — borrow ends here
s.push_str(" world"); // mutable borrow is now fine
```

**Temporary lifetime gotcha.** A temporary value normally drops at the end of
the statement that created it, so you cannot hold a reference to it past the
semicolon — with one exception. When `&temp` is the direct initializer of a
`let`, *temporary lifetime extension* keeps it alive as long as the binding:

```rust
let s: &str = &String::from("temp"); // compiles — temporary is extended
println!("{s}");
```

Extension does not reach through a method call, so this similar-looking line
fails:

```rust
// COMPILE ERROR[E0716]: temporary value dropped while borrowed
let s: &str = String::from("temp").as_str();
println!("{s}");
```

Fix: bind the owned value to a name first so its lifetime extends over the
borrow.

**Drop order.** Locals drop in reverse declaration order (LIFO) at the end of
their scope. This is observable via `Drop` implementations and matters when
resources have ordering constraints.

---

## 03 — Lifetimes and `'static`

`'static` as a *bound* does not mean "lives for the whole program". It means
"contains no non-static references" — i.e., the value *could* live forever if
kept alive. An owned `String` satisfies `T: 'static` even though it will be
dropped normally.

```rust
fn needs_static<T: 'static>(_: &T) {}

let owned = String::from("heap-allocated");
needs_static(&owned); // works — String owns its data, holds no borrows
```

A struct that holds a *non-static* reference does not satisfy `'static`:

```rust
struct Wrapper<'a> { s: &'a str }

let text = String::from("hello");
// needs_static(&Wrapper { s: &text }); // COMPILE ERROR[E0597]: `text` does not live long enough
```

Note that it depends on the reference, not the type: `Wrapper { s: "hi" }` is
a `Wrapper<'static>` (string literals are `&'static str`), so it *does* pass.

This comes up most often with `std::thread::spawn`, which requires its closure
to be `'static` because the thread may outlive the caller. `move` fixes it by
transferring ownership into the closure:

```rust
let data = String::from("hello");
std::thread::spawn(move || println!("{data}")); // fine — closure owns data
```

**Lifetime elision** hides explicit annotations in common patterns. The two
signatures below are equivalent:

```rust
fn first_word(s: &str) -> &str          // elided
fn first_word<'a>(s: &'a str) -> &'a str // explicit
```

When a function takes multiple reference inputs, elision may not apply and you
must write explicit lifetimes to tell the compiler which input the output borrows
from.

---

## 04 — Closures: Capture Mode and Fn Traits

The compiler infers how a closure captures its environment using the least
restrictive mode that satisfies the closure's usage:

| What the closure does | Capture mode |
|-----------------------|--------------|
| Reads the value       | `&T`         |
| Mutates the value     | `&mut T`     |
| Consumes/moves the value | `T` (move) |

Use `move` to force ownership transfer — required when passing closures to
threads:

```rust
// COMPILE ERROR[E0373]: closure may outlive the current function, but it borrows `s`
std::thread::spawn(|| println!("{s}"));

// Fix:
std::thread::spawn(move || println!("{s}"));
```

The three closure traits form a hierarchy:

- **`Fn`** — reads captured values. Callable any number of times.
- **`FnMut`** — mutates captured values. Callable multiple times (caller needs
  `&mut`). Every `Fn` is also `FnMut`.
- **`FnOnce`** — moves out of a captured value. Callable exactly once. Every
  `FnMut` is also `FnOnce`.

A `FnOnce` parameter accepts *any* closure. An `Fn` parameter only accepts
closures that don't mutate or consume their captures.

**Returning closures.** `impl Fn(...)` in return position works when all code
paths return the same concrete type. Every closure has its own type, so if
branches return *different* closures, use `Box<dyn Fn(...)>`:

```rust
// COMPILE ERROR[E0308]: `if` and `else` have incompatible types
fn pick(flag: bool, n: i32) -> impl Fn(i32) -> i32 {
    if flag { move |x| x + n } else { move |x| x * n }
}

// Fix:
fn pick(flag: bool, n: i32) -> Box<dyn Fn(i32) -> i32> {
    if flag { Box::new(move |x| x + n) } else { Box::new(move |x| x * n) }
}
```

The catch: closures that capture nothing (`|x| x + 1` vs `|x| x * 2`) *do*
compile here, because both coerce to the same fn pointer type, `fn(i32) -> i32`.

---

## 05 — Integer Overflow, `as` Truncation, and `usize`

**Overflow behaviour differs by build mode.** In debug builds, integer overflow
panics at runtime. In release builds, it wraps silently (two's complement).
Neither is usually what you want. Use the explicit arithmetic methods:

```rust
let x: u8 = 255;
x.wrapping_add(1)    // → 0       (always wraps)
x.saturating_add(1)  // → 255     (clamps at max)
x.checked_add(1)     // → None    (returns Option)
x.overflowing_add(1) // → (0, true) (value + did-it-overflow flag)
```

**`as` never errors or panics — it truncates.** This is a common source of
silent bugs:

```rust
300u32 as u8    // → 44    (300 % 256)
-1i32  as u32   // → 4294967295  (u32::MAX)
1.9f64 as i32   // → 1    (truncates toward zero, does not round)
1e40f64 as u64  // → u64::MAX  (saturates for out-of-range floats)
f64::NAN as u32 // → 0
```

**`usize` is platform-dependent.** It is 64 bits on 64-bit targets and 32 bits
on 32-bit targets. You cannot mix `usize` and `u64` in arithmetic without an
explicit cast. Casting `usize → u64` is always safe; `u64 → usize` can
truncate on 32-bit platforms.

---

## 06 — Iterators: Variants and Laziness

Three methods, three different things:

| Method | Yields | Consumes the collection? |
|--------|--------|--------------------------|
| `.iter()` | `&T` | No |
| `.iter_mut()` | `&mut T` | No |
| `.into_iter()` | `T` | Yes |

`for x in collection` desugars to `for x in collection.into_iter()` and
*consumes* the collection. `for x in &collection` is equivalent to
`.iter()` and leaves the collection alive.

```rust
let v = vec![1, 2, 3];
for x in v { ... }     // v consumed
// println!("{v:?}");  // COMPILE ERROR[E0382]: borrow of moved value: `v`
```

**Iterator adapters are lazy.** `.map()`, `.filter()`, `.take()`, and friends
do nothing until the iterator is consumed by a terminal operation like
`.collect()`, `.for_each()`, `.sum()`, `.count()`, `.any()`, etc.

```rust
let chain = (0..5)
    .inspect(|x| println!("running for {x}")) // won't print yet
    .filter(|x| x % 2 == 0)
    .map(|x| x * 100);

let result: Vec<i32> = chain.collect(); // NOW it runs
```

Building a chain and forgetting to consume it does nothing at runtime. Adapters
are `#[must_use]`, so a bare unconsumed chain gets a warning ("iterators are
lazy and do nothing unless consumed") — but binding it to `_` or an
underscore-prefixed name silences the warning, and the compiler's own help
text suggests exactly that:

```rust
let _forgotten = (0..3).inspect(|x| println!("{x}")); // no output, no warning
```

Use `.for_each()` when you want side effects and aren't collecting a value.

---

## 07 — Option and Result: Conversions and `?`

The two error-handling types are related but distinct. Key conversion methods:

**`Result → Option`**

```rust
Ok(42).ok()    // → Some(42)
Err("x").ok()  // → None  (error is silently discarded)
```

Use `.ok()` only when you genuinely don't care about the error. Use `.map_err()`
or `?` when you want to propagate it.

**`Option → Result`**

```rust
Some(10).ok_or("missing") // → Ok(10)
None.ok_or("missing")     // → Err("missing")
```

`.ok_or_else(|| ...)` is the lazy variant — use it when constructing the error
value is expensive.

**`transpose()` — `Option<Result<T,E>>` ↔ `Result<Option<T>,E>`**

Comes up when you have an optional value that might fail to parse:

```rust
let parsed: Option<Result<i32, _>> = input.map(|s| s.parse());
let flipped: Result<Option<i32>, _> = parsed.transpose();
// Now you can use ? on it in a function returning Result
```

**`?` operator.** On a `Result`, it unwraps `Ok` or returns `Err` early. On an
`Option`, it unwraps `Some` or returns `None` early. The enclosing function's
return type must match.

```rust
fn parse_and_double(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.parse()?; // returns Err early on failure
    Ok(n * 2)
}
```

---

## 08 — Trait Objects: `dyn Trait` and Dyn Compatibility

`dyn Trait` is *unsized* — the compiler does not know its size at compile time.
It cannot live on the stack directly; it must be behind a pointer:

```rust
// COMPILE ERROR[E0277]: the size for values of type `dyn Draw` cannot be known at compilation time
let shape: dyn Draw = Circle { radius: 1.0 };

// Fix: use Box, & , or Arc
let shape: Box<dyn Draw> = Box::new(Circle { radius: 1.0 });
let shape: &dyn Draw = &Circle { radius: 1.0 };
```

A `&dyn Trait` is a *fat pointer* — two words: a pointer to the data and a
pointer to the vtable. A `&T` is one word. This doubles the size:

```
size of &i32      = 8 bytes
size of &dyn Draw = 16 bytes
```

**Dyn compatibility** (called *object safety* before Rust 1.83). Not every
trait can be used as `dyn Trait`. Methods callable through `dyn` must not be
generic over types, return `Self`, or lack a `self` receiver. A trait with a
generic method is not dyn compatible, because the compiler cannot build a
vtable that covers all possible type instantiations:

```rust
trait Converter {
    fn convert<T: Display>(&self, val: T) -> String; // generic — not dyn compatible
}

// COMPILE ERROR[E0038]: the trait `Converter` is not dyn compatible
let _: Box<dyn Converter> = Box::new(MyConverter);
```

Fix: split the trait into non-generic variants with concrete types in their
signatures, or use an enum to dispatch between a known set of types.

Or keep the method and opt it out of the vtable with `where Self: Sized`. The
trait stays dyn compatible; that one method just can't be called through `dyn`:

```rust
trait Describe {
    fn name(&self) -> String;
    fn describe<T: Display>(&self, val: T) -> String where Self: Sized { /* ... */ }
}

let d: Box<dyn Describe> = Box::new(MyConverter); // fine
d.name();         // fine
// d.describe(42); // COMPILE ERROR: the `describe` method cannot be invoked on a trait object
```

**`impl Trait` vs `dyn Trait`.**

- `impl Trait` in return position: static dispatch. The compiler generates a
  monomorphized copy per concrete type. Zero runtime cost. All call sites get
  the same concrete type.
- `dyn Trait`: dynamic dispatch via vtable. One function, any type at runtime.
  Slight indirection per call. Necessary for heterogeneous collections.

---

## 09 — Strings: `&str` vs `String` and UTF-8 Indexing

Two types, one encoding:

- **`&str`** — a borrowed reference to a UTF-8 byte slice. Can point into the
  binary (string literals) or into a heap-allocated `String`. Does not own the
  data; immutable.
- **`String`** — heap-allocated, growable, owned UTF-8 buffer. Derefs to `&str`,
  so any function accepting `&str` also accepts `&String`.

Prefer `&str` as a function parameter — it accepts both without allocation:

```rust
fn greet(name: &str) -> String { format!("hello, {name}") }

greet("literal");              // &str directly
greet(&String::from("owned")); // deref coercion
```

**Strings are UTF-8, not arrays of chars.** `.len()` returns the *byte* count.
`.chars().count()` returns the *character* count. These differ for non-ASCII:

```
"hello"  → len=5,  chars=5
"héllo"  → len=6,  chars=5   ('é' is 2 bytes)
"日本語"  → len=9,  chars=3   (3 bytes per char)
```

**Byte-range indexing panics on non-character boundaries:**

```rust
let s = "héllo";
let _ = &s[0..1]; // fine — byte 0 is 'h'
let _ = &s[1..2]; // PANIC — byte 1 is the second byte of 'é'
```

Fix: use character-aware operations:

```rust
s.chars().nth(1)   // second character, no panic
s.char_indices()   // (byte_offset, char) pairs
```

**String concatenation with `+` moves the left side:**

```rust
let s = s1 + &s2; // s1 is moved; s2 is borrowed
// s1 is now gone
```

`format!` is cleaner for multi-part assembly and doesn't consume anything.

---

## 10 — Async: Lazy Futures, Sequential Await, and Send

**Futures are lazy.** Calling an `async fn` returns a `Future` but does not run
the function body. Nothing happens until the future is polled by an executor
(via `.await` or `tokio::spawn`).

```rust
let future = say_hello(); // body has NOT run
println!("about to await");
future.await;             // body runs now
```

**Two sequential `.await`s run sequentially.** Each one suspends the task until
that future completes before the next one starts:

```rust
slow_task("A", 80).await; // ~80ms
slow_task("B", 80).await; // another ~80ms
// total: ~160ms
```

Use `tokio::join!` to run futures concurrently on the same task:

```rust
tokio::join!(slow_task("C", 80), slow_task("D", 80));
// total: ~80ms — both tasks progress simultaneously
```

Use `tokio::spawn` to run on the thread pool (true parallelism). Spawned
futures must be `'static + Send` — they must own their data and be safe to move
between threads.

**`Rc` is not `Send`.** Using `Rc` inside a spawned task is a compile error.
Use `Arc` for shared ownership across tasks.

**Holding a non-`Send` type across an `.await` point** makes the whole future
non-`Send`, even if that type is only used before the await:

```rust
async fn bad() {
    let rc = Rc::new(42);
    some_async_fn().await; // rc is held across this await
    println!("{rc}");
}

// COMPILE ERROR: future cannot be sent between threads safely
tokio::spawn(bad());
```

Defining `bad` compiles fine; the error appears only where the future must be
`Send`, such as `tokio::spawn`. Awaiting it directly in the current task works.

Fix: drop the non-`Send` value in a nested block before the `.await`.

**Never use `std::thread::sleep` in async code.** It blocks the OS thread,
starving all other tasks scheduled on that thread. Use `tokio::time::sleep`
instead — it yields control to the executor.

---

## 11 — Shadowing, `#[derive]`, and `impl` vs `dyn`

**Shadowing** creates a new binding with the same name, hiding the previous
one. Unlike `mut`, it can change the type:

```rust
let x = 5;
let x = x + 1;    // new binding, value 6
let x = x * 2;    // new binding, value 12
println!("{x}");   // 12

let input = "  42  ";
let input = input.trim();            // &str → &str
let input: i32 = input.parse().unwrap(); // &str → i32, same name
```

Shadowing is scoped — the outer binding is restored when the inner scope ends.

**`#[derive]`** generates standard trait implementations. Without it you cannot
print, compare, clone, sort, or use a type as a `HashMap` key. Add it to
essentially every type you define:

```rust
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Point { x: i32, y: i32 }
```

Forgetting `Debug` means `{:?}` won't compile. Forgetting `PartialEq` means
`==` won't compile. Forgetting `Ord` means `.sort()` won't compile.

**`impl Trait` vs `dyn Trait` in return position.**

`impl Trait` is static dispatch: the compiler monomorphizes, generating a
concrete implementation per call site. Zero runtime overhead, but every code
path must return the *same* concrete type — two different closures are different
types even when they have identical signatures.

```rust
// COMPILE ERROR: different closures are different types
fn pick(flag: bool) -> impl Fn(i32) -> i32 {
    if flag { |x| x + 1 } else { |x| x * 2 }
}
```

`dyn Trait` is dynamic dispatch: a fat pointer to the concrete value plus a
vtable. One function, any type at runtime. Use it when code paths diverge or
when storing mixed types in a collection.

```rust
fn pick(flag: bool) -> Box<dyn Fn(i32) -> i32> {
    if flag { Box::new(|x| x + 1) } else { Box::new(|x| x * 2) }
}
```

`Box<dyn Fn(...)>` is a fat pointer (16 bytes on 64-bit), twice the size of a
plain reference.

---

## Running all examples

```sh
for n in 01 02 03 04 05 06 07 08 09 10 11; do
    echo "=== example $n ==="
    cargo run -q --example $(ls examples/${n}_*.rs | xargs basename -s .rs)
done
```


---

## Acknowledgements

The examples and explanations in this repository were written with the help of
[Claude Code](https://claude.com/claude-code).

