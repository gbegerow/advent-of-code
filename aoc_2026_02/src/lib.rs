// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/02
    Solution idea:

*/
// use aoc_utils::grid::Grid;
use std::{error::Error, num::ParseIntError, result::Result};

#[tracing::instrument]
pub fn aoc_2026_02_a(input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    //
    // let grid = input.parse::<Grid<char>>().expect("valid grid");
    // let x =input.trim().lines().map(|l| .... )
    // for line in input.trim().lines() {
    //     //
    // }
    Ok(0)
}

#[tracing::instrument]
pub fn aoc_2026_02_b(_input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    // -> std::result::Result<usize, Box<dyn Error>>
    Ok(0)
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2026_02_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_02_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_02_a() {
        assert_eq!(super::aoc_2026_02_a(super::INPUT).unwrap(), 0);
    }

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2026_02_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_02_b(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_02_b() {
        assert_eq!(super::aoc_2026_02_b(super::INPUT).unwrap(), 0);
    }

    const TEST_INPUT: &str = "";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
