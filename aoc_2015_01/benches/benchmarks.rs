use aoc_2015_01::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

#[divan::bench]
fn part1() {
    aoc_2015_01_a(divan::black_box(INPUT));
}

#[divan::bench]
fn part2() {
    aoc_2015_01_b(divan::black_box(INPUT));
}
