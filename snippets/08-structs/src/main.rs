struct Counter {
    name: String,
    hits: u32,
}

impl Counter {
    fn new(name: &str) -> Self {
        Self { name: name.to_string(), hits: 0 }
    }

    fn hit(&mut self) {
        self.hits += 1;
    }

    fn label(&self) -> String {
        format!("{}: {}", self.name, self.hits)
    }

    fn finish(self) -> u32 {
        self.hits
    }
}

fn main() {
    let mut c = Counter::new("page");
    c.hit();
    c.hit();
    println!("{}", c.label());
    let total = c.finish(); // `c` is consumed here
    println!("total {total}");
}
