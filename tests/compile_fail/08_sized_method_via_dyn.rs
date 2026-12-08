// examples/08_traits.rs: calling a `where Self: Sized` method through `dyn Trait`.
trait Describe {
    fn name(&self) -> String;
    fn describe<T: std::fmt::Display>(&self, val: T) -> String
    where
        Self: Sized,
    {
        format!("{} describes {val}", self.name())
    }
}

struct StringConverter;

impl Describe for StringConverter {
    fn name(&self) -> String {
        "StringConverter".to_string()
    }
}

fn main() {
    let d: Box<dyn Describe> = Box::new(StringConverter);
    d.describe(42);
}
