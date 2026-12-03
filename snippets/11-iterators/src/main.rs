fn main() {
    let text = "alpha\n\nbeta\n  \ngamma";

    let non_empty = text.lines().filter(|l| !l.trim().is_empty()).count();
    let lens: Vec<usize> = text.lines().map(|l| l.len()).collect();
    let valid = "abc-123"
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

    println!("{non_empty} {lens:?} {valid}");
}
