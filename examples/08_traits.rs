fn main() {
    println!("=== dyn Trait Must Live Behind a Pointer ===");

    // `dyn Trait` is unsized — the compiler doesn't know how large it is at compile time.
    // It CANNOT live on the stack directly; it must be behind a pointer.

    // COMPILE ERROR[E0277]: the size for values of type `dyn Draw` cannot be known
    // at compilation time (plus E0308 mismatched types: `Circle` is not `dyn Draw`)
    // (checked by tests/compile_fail/08_dyn_on_stack.rs)
    // let shape: dyn Draw = Circle { radius: 1.0 };

    // Fix: use Box<dyn Trait> (heap), &dyn Trait (borrowed), Arc<dyn Trait> (shared)
    let shapes: Vec<Box<dyn Draw>> = vec![
        Box::new(Circle { radius: 3.0 }),
        Box::new(Rect { w: 4.0, h: 5.0 }),
    ];
    for s in &shapes {
        s.draw();
    }

    // &dyn Trait — no allocation, just a fat pointer to an existing value
    let c = Circle { radius: 1.0 };
    draw_it(&c); // coerces &Circle to &dyn Draw

    println!("\n=== Fat Pointers: &dyn Trait Is Twice the Size ===");

    // A &dyn Trait is a "fat pointer": (data ptr, vtable ptr)
    // The vtable holds pointers to the concrete type's method implementations.
    println!("size of &i32        = {} bytes", std::mem::size_of::<&i32>());
    println!("size of &dyn Draw   = {} bytes", std::mem::size_of::<&dyn Draw>());
    println!("size of Box<dyn Draw> = {} bytes", std::mem::size_of::<Box<dyn Draw>>());

    println!("\n=== Dyn Compatibility (formerly \"Object Safety\") ===");

    // Not every trait can be used as `dyn Trait`. A trait must be "dyn compatible"
    // (the term was "object safe" before Rust 1.83). Methods callable through
    // `dyn Trait` must not:
    //   - be generic over types (vtable can't encode every instantiation)
    //   - return `Self` (the caller doesn't know the concrete size)
    //   - lack a `self` receiver (associated functions have nothing to dispatch on)
    //
    // Escape hatch: add `where Self: Sized` to an offending method. It is then
    // left out of the vtable — callable on concrete types, but not via dyn —
    // and the rest of the trait stays dyn compatible.
    //
    // The `Converter` trait below is NOT dyn compatible because `convert` is generic.

    // COMPILE ERROR[E0038]: the trait `Converter` is not dyn compatible
    // (checked by tests/compile_fail/08_not_dyn_compatible.rs)
    // let _: Box<dyn Converter> = Box::new(StringConverter);

    // The concrete type works fine — dyn compatibility only matters for dyn usage
    let c = StringConverter;
    println!("Converter::convert(\"hello\"): {}", c.convert("hello"));
    println!("Converter::convert(42):      {}", c.convert(42i32));

    // Fix 1: split into non-generic traits, one per input type
    let converters: Vec<Box<dyn ConvertStr>> = vec![
        Box::new(StringConverter),
        Box::new(UpperConverter),
    ];
    for conv in &converters {
        println!("ConvertStr: {}", conv.convert_str("world"));
    }

    // Fix 2: keep the generic method but opt it out of dyn with `where Self: Sized`
    let d: Box<dyn Describe> = Box::new(StringConverter);
    println!("Describe::name via dyn: {}", d.name());
    // COMPILE ERROR (no error code): the `describe` method cannot be invoked on a trait object
    // (checked by tests/compile_fail/08_sized_method_via_dyn.rs)
    // d.describe(42);
    println!("Describe::describe on concrete type: {}", StringConverter.describe(42));

    println!("\n=== impl Trait vs dyn Trait ===");

    // `impl Trait` in return position: static dispatch.
    //   - Single concrete type is monomorphized at compile time.
    //   - Zero runtime cost, but all callers get the same type.
    let f = make_adder_static(5);
    println!("impl Fn static: {}", f(3));

    // `dyn Trait`: dynamic dispatch.
    //   - Any concrete type, resolved at runtime via vtable.
    //   - Slight overhead per call, but enables heterogeneous collections.
    let g = make_adder_dynamic(5);
    println!("dyn  Fn dynamic: {}", g(3));
}

fn draw_it(s: &dyn Draw) {
    s.draw();
}

trait Draw {
    fn draw(&self);
}

struct Circle { radius: f64 }
struct Rect { w: f64, h: f64 }

impl Draw for Circle {
    fn draw(&self) { println!("  Circle(r={})", self.radius); }
}
impl Draw for Rect {
    fn draw(&self) { println!("  Rect({}x{})", self.w, self.h); }
}

// NOT dyn compatible: generic method — vtable can't encode all instantiations
trait Converter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String;
}

struct StringConverter;

impl Converter for StringConverter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String {
        format!("converted: {val}")
    }
}

// Dyn-compatible equivalent: concrete type in the signature
trait ConvertStr {
    fn convert_str(&self, s: &str) -> String;
}

impl ConvertStr for StringConverter {
    fn convert_str(&self, s: &str) -> String { format!("converted: {s}") }
}

// Dyn compatible despite a generic method: `where Self: Sized` removes
// `describe` from the vtable, so it can't be called through `dyn Describe`.
trait Describe {
    fn name(&self) -> String;
    fn describe<T: std::fmt::Display>(&self, val: T) -> String
    where
        Self: Sized,
    {
        format!("{} describes {val}", self.name())
    }
}

impl Describe for StringConverter {
    fn name(&self) -> String { "StringConverter".to_string() }
}

struct UpperConverter;
impl ConvertStr for UpperConverter {
    fn convert_str(&self, s: &str) -> String { s.to_uppercase() }
}

fn make_adder_static(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_adder_dynamic(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + n)
}
