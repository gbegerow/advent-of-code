// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/03
    Solution idea:
    Sqares not rectangles! All sides must be equaly long
    for every tree scan down. if there is another there must be equidistant, symmetrical trees for a sqare
    input is a single grid

    square => # at x+dx/y+dy means # at x-dy/y+ dx  and # at x+dx+dy / y+dx+dy (?) Formeln für Koordinaten überprüfen
    First scan always to right/down. pixel live on circle but with discreet coordinates

    no time today
*/
use aoc_utils::grid::Grid;
use std::error::Error;

#[tracing::instrument]
pub fn aoc_2026_03_a(input: &str) -> Result<usize, Box<dyn Error>> {
    let grid = input.parse::<Grid<char>>()?;

    Ok(0)
}

#[tracing::instrument]
pub fn aoc_2026_03_b(_input: &str) -> Result<usize, Box<dyn Error>> {
    // -> std::result::Result<usize, Box<dyn Error>>
    Ok(0)
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT[0], 1)]
    #[case(TEST_INPUT[1], 1)]
    #[case(TEST_INPUT[2], 1)]
    #[case(TEST_INPUT[3], 1)]
    #[case(TEST_INPUT[4], 2)]
    #[case(TEST_INPUT[5], 2)]
    #[case(TEST_INPUT[6], 2)]
    #[case(TEST_INPUT[7], 5)]
    #[case(TEST_INPUT[8], 30)]
    fn aoc_2026_03_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_03_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_03_a() {
        assert_eq!(super::aoc_2026_03_a(super::INPUT).unwrap(), 0);
    }

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2026_03_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_03_b(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_03_b() {
        assert_eq!(super::aoc_2026_03_b(super::INPUT).unwrap(), 0);
    }

    const TEST_INPUT: Vec<&str> = vec![
        "#...#
         .....
         .....
         .....
         #...#",
        ".#..#
         .....
         .....
         .#..#
         .....",
        ".....
         .....
         .##..
         .##..
         .....",
        "#.###
         .##.#
         ##.##
         .#.#.
         .##.#",
        // 2 squares
        "#..#
         .##.
         .##.
         #..#",
        "#...#
         .....
         ..#.#
         .....
         #.#.#",
        "#...#..
         .......
         ..#...#
         .......
         #...#..
         .......
         ..#...#",
        ".##..
         .##.#
         .....
         #.##.
         ..##.",
        // 5 squares
        "#.#.#
         .....
         #.#.#
         .....
         #.#.#",
        // 30 sqares
        "#####
         #####
         #####
         #####
         #####",
    ];
}
