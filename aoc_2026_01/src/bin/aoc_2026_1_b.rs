// binary for perf tests etc.
use aoc_2026_01::{aoc_2026_01_b, INPUT};

#[tracing::instrument]
fn main() {
    tracing_subscriber::fmt::init();

    println!("Part B {:#?}", aoc_2026_01_b(INPUT));
}
