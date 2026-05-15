fn main() {
    println!("=== dyn Trait Must Live Behind a Pointer ===");

    // `dyn Trait` is unsized — the compiler doesn't know how large it is at compile time.
    // It CANNOT live on the stack directly; it must be behind a pointer.

    // COMPILE ERROR: `dyn Draw` doesn't have a known size at compile-time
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

    println!("\n=== Object Safety ===");

    // Not every trait can be used as `dyn Trait`. A trait must be "object-safe":
    //   - No generic methods (vtable can't encode a generic)
    //   - No methods returning `Self`
    //   - No associated functions without `self`
    //
    // The `Converter` trait below is NOT object-safe because `convert` is generic.

    // COMPILE ERROR: `Converter` cannot be made into an object
    // let _: Box<dyn Converter> = Box::new(StringConverter);
    // ^ the trait `Converter` cannot be made into an object

    // The concrete type works fine — object safety only matters for dyn usage
    let c = StringConverter;
    println!("Converter::convert(\"hello\"): {}", c.convert("hello"));
    println!("Converter::convert(42):      {}", c.convert(42i32));

    // Fix: split into non-generic traits, one per input type
    let converters: Vec<Box<dyn ConvertStr>> = vec![
        Box::new(StringConverter),
        Box::new(UpperConverter),
    ];
    for conv in &converters {
        println!("ConvertStr: {}", conv.convert_str("world"));
    }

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

// NOT object-safe: generic method — vtable can't encode all instantiations
trait Converter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String;
}

struct StringConverter;

impl Converter for StringConverter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String {
        format!("converted: {val}")
    }
}

// Object-safe equivalent: concrete type in the signature
trait ConvertStr {
    fn convert_str(&self, s: &str) -> String;
}

impl ConvertStr for StringConverter {
    fn convert_str(&self, s: &str) -> String { format!("converted: {s}") }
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
