fn split_pair(src: &str, sep: &str) -> Option<(&str, &str)> {
    let i = src.find(sep)?;
    Some((&src[..i], &src[i + sep.len()..]))
}

fn main() {
    let line = String::from("mode=fast");
    if let Some((key, value)) = split_pair(&line, "=") {
        println!("{key} -> {value}");
    }
}
