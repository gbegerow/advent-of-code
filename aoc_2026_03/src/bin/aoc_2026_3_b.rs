// binary for perf tests etc.
use aoc_2026_03::{aoc_2026_03_b, INPUT};

#[tracing::instrument]
fn main() {
    tracing_subscriber::fmt::init();

    println!("Part B {:#?}", aoc_2026_03_b(INPUT));
}
