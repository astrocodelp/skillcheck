fn add_tax(price: u32, percent: u32) -> u32 {
    price + price * percent / 100
}

fn main() {
    println!("{}", add_tax(200, 10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_ten_percent() {
        assert_eq!(add_tax(200, 10), 220);
    }

    #[test]
    #[ignore = "needs the real network"]
    fn later() {
        todo!("write this test");
    }
}
