fn consume(s: String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("walrus");
    let backup = name.clone(); // an explicit, visible copy
    let n = consume(name); // `name` moves into `consume`
    println!("{n} {backup}");
}
