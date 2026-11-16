// binary for perf tests etc.
use aoc_2015_07::{INPUT, aoc_2015_07_a};

#[tracing::instrument]
fn main() {
    tracing_subscriber::fmt::init();

    println!("Part A {:?}", aoc_2015_07_a(INPUT, "a"));
}
