// binary for perf tests etc.
use aoc_2025_10::{INPUT, aoc_2025_10_a};

#[tracing::instrument]
fn main() {
    tracing_subscriber::fmt::init();

    println!("Part A {:#?}", aoc_2025_10_a(INPUT));
}
