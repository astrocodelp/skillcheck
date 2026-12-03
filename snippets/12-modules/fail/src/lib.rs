#![deny(dead_code)] // what `clippy -- -D warnings` does to warnings

mod limits {
    pub const MAX_BODY_LINES: usize = 500;
}
