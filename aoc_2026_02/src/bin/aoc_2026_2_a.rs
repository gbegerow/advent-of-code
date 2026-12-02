// binary for perf tests etc.
use aoc_2026_02::{aoc_2026_02_a, INPUT};

#[tracing::instrument]
fn main() {
    tracing_subscriber::fmt::init();

    println!("Part A {:#?}", aoc_2026_02_a(INPUT));
}
