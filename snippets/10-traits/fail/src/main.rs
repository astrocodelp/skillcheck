trait Shape {
    fn area(&self) -> f64;
}

fn total(shapes: Vec<dyn Shape>) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {}
