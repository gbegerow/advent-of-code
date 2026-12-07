// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/06
    Solution idea:
    Terminal graph layout! Geil!!! :D :D :D

    Do we want to go full neato? https://www.graphviz.org/documentation/GKN04.pdf

    Distance is just length of path?
    This is an undirected graph, but input is given as directed (really? does this hold up in part 2?)

    Do we need to layout? Middle = equal distance to edge nodes in 4 directions
    This is a grid, but it is complete? Make it an ungraph and check.
    we need 4 nodes with 2 edges,
    number of edge nodes with 3 edges must be divisible by 4
    just walk |edge| / 2 steps from corner and then again at 90°
    We must reach middle from all 4 corners that way.

    make dot from input:
    Surround instructions by "digraph {", replace - wth ->, append "}"

    dot -Tsvg -O -Kneato input.dot

    I don't get the time today, now it will be rumbling in the back of my brain :-(
*/
// use aoc_utils::grid::Grid;
use std::{error::Error, num::ParseIntError, result::Result};

type Id = u16;
type Adjacencies = Vec<[Id;4]>;

struct Graph {
    adjacancies: Adjacencies,
}

#[tracing::instrument]
pub fn aoc_2026_06_a(input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    let g: Adjacencies =input.trim().lines().map(|l| .... )
    Ok(0)
}

#[tracing::instrument]
pub fn aoc_2026_06_b(_input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    // -> std::result::Result<usize, Box<dyn Error>>
    Ok(0)
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2026_06_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_06_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_06_a() {
        assert_eq!(super::aoc_2026_06_a(super::INPUT).unwrap(), 0);
    }

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2026_06_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_06_b(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_06_b() {
        assert_eq!(super::aoc_2026_06_b(super::INPUT).unwrap(), 0);
    }

    const TEST_INPUT: &str = "";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
