fn first_word(s: &str) -> Option<&str> {
    s.split_whitespace().next()
}

fn parse_port(s: &str) -> Result<u16, String> {
    let word = first_word(s).ok_or("no input")?;
    let port = word.parse::<u16>().map_err(|e| e.to_string())?;
    Ok(port)
}

fn main() {
    println!("{:?}", parse_port("8080 extra"));
    println!("{:?}", parse_port("  "));
    println!("{:?}", parse_port("99999"));
}
