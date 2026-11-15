// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2015/day/07
    Solution idea:

*/
// use aoc_utils::grid::Grid;

#[tracing::instrument]
pub fn aoc_2015_07_a(input: &str) -> usize {
    // let grid = input.parse::<Grid<char>>().expect("valid grid");
    // let x =input.trim().lines().map(|l| .... )
    // for line in input.trim().lines() {
    //     //
    // }
    0
}

#[tracing::instrument]
pub fn aoc_2015_07_b(_input: &str) -> usize {
    0
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2015_07_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_07_a(input), expected);
    }

    #[test]
    fn aoc_2015_07_a() {
        assert_eq!(super::aoc_2015_07_a(super::INPUT), 0);
    }

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2015_07_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_07_b(input), expected);
    }

    #[test]
    fn aoc_2015_07_b() {
        assert_eq!(super::aoc_2015_07_b(super::INPUT), 0);
    }

    const TEST_INPUT: &str = "";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
