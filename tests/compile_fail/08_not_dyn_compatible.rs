// examples/08_traits.rs: a trait with a generic method used as `dyn Trait`.
trait Converter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String;
}

struct StringConverter;

impl Converter for StringConverter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String {
        format!("converted: {val}")
    }
}

fn main() {
    let _: Box<dyn Converter> = Box::new(StringConverter);
}
