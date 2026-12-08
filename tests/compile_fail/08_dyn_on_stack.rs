// examples/08_traits.rs: a `dyn Trait` local without a pointer.
trait Draw {
    fn draw(&self);
}

struct Circle {
    radius: f64,
}

impl Draw for Circle {
    fn draw(&self) {
        println!("Circle(r={})", self.radius);
    }
}

fn main() {
    let shape: dyn Draw = Circle { radius: 1.0 };
    shape.draw();
}
