fn main() {
    // Cargo passes these in from Cargo.toml at compile time.
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}
