fn consume(s: String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("walrus");
    let n = consume(name);
    println!("{n} {name}");
}
