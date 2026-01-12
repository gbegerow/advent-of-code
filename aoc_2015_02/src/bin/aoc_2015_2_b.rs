// binary for perf tests etc.
use aoc_2015_02::{aoc_2015_02_b, INPUT};

#[tracing::instrument]
fn main() {
    tracing_subscriber::fmt::init();

    println!("Part B {}", aoc_2015_02_b(INPUT));
}
