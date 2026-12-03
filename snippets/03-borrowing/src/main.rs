fn main() {
    let mut scores = vec![1, 2, 3];

    let first = &scores[0];
    println!("first = {first}");
    scores.push(4); // fine: `first` is not used after this point

    let a = &mut scores;
    a.push(5);
    let b = &mut scores; // fine: `a` is finished
    b.push(6);
    println!("{scores:?}");
}
