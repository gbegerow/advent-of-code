use aoc_2026_01::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

#[divan::bench]
fn part1() {
    aoc_2026_01_a(divan::black_box(INPUT)).unwrap();
}

#[divan::bench]
fn part2() {
    aoc_2026_01_b(divan::black_box(INPUT)).unwrap();
}
