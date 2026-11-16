use aoc_2015_07::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

#[divan::bench]
fn part1() {
    aoc_2015_07_a(divan::black_box(INPUT), "a").unwrap();
}

#[divan::bench]
fn part2() {
    aoc_2015_07_b(divan::black_box(INPUT), "a").unwrap();
}
