struct Counter {
    name: String,
    hits: u32,
}

impl Counter {
    fn new(name: &str) -> Self {
        Self { name: name.to_string(), hits: 0 }
    }

    fn label(&self) -> String {
        format!("{}: {}", self.name, self.hits)
    }

    fn finish(self) -> u32 {
        self.hits
    }
}

fn main() {
    let c = Counter::new("page");
    let total = c.finish();
    println!("{} {total}", c.label());
}
