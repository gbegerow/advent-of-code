// binary for perf tests etc.
use aoc_2015_07::{INPUT, aoc_2015_07_b};

#[tracing::instrument]
fn main() {
    tracing_subscriber::fmt::init();

    println!("Part B {:?}", aoc_2015_07_b(INPUT, "a"));
}
