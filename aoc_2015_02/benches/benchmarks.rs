use aoc_2015_02::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

#[divan::bench]
fn part1() {
    aoc_2015_02_a(divan::black_box(INPUT));
}

#[divan::bench]
fn part2() {
    aoc_2015_02_b(divan::black_box(INPUT));
}
