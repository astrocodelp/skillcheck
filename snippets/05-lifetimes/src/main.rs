fn split_pair<'a>(src: &'a str, sep: &str) -> Option<(&'a str, &'a str)> {
    let i = src.find(sep)?;
    Some((&src[..i], &src[i + sep.len()..]))
}

fn main() {
    let line = String::from("mode=fast");
    if let Some((key, value)) = split_pair(&line, "=") {
        println!("{key} -> {value}");
    }
}
