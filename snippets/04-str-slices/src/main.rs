fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("hello world");
    println!("{}", shout(&owned)); // &String becomes &str
    println!("{}", shout("literal")); // a literal is already &str
    println!("{}", shout(&owned[..5])); // a slice of the first 5 bytes
}
