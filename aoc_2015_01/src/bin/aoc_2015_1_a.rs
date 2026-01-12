// binary for perf tests etc.
use aoc_2015_01::{aoc_2015_01_a, INPUT};

#[tracing::instrument]
fn main() {
    tracing_subscriber::fmt::init();

    println!("Part A {}", aoc_2015_01_a(INPUT));
}
