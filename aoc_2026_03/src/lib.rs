// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/03
    Solution idea:
    Sqares, not rectangles! All sides must be equaly long
    for every tree scan down. if there is another there must be equidistant, symmetrical trees for a sqare
    input is a single grid

    square => # at x+dx/y+dy means # at x-dy/y+ dx  and # at x+dx+dy / y+dx+dy (?) Formeln für Koordinaten überprüfen
    First scan always to right/down. pixel live on circle but with discreet coordinates

    no time today
*/
use aoc_utils::grid::Grid;
use glam::IVec2;
use std::error::Error;

#[tracing::instrument]

fn count_sqares(input: &str, grid_aligned: bool) -> Result<usize, Box<dyn Error>> {
    let grid = input.parse::<Grid<char>>()?;
    // println!("{grid:#}");

    let test_relative_position = if grid_aligned {
        |p1: IVec2, p2: IVec2| p2.y == p1.y && p2.x > p1.x
    } else {
        |p1: IVec2, p2: IVec2| p2.y >= p1.y && p2.x > p1.x
    };

    let mut count = 0;
    for (p1, _) in grid.iter_with_positions().filter(|&(_, c)| *c == '#') {
        // scan to x+, # right of current pos only
        for (p2, _) in grid
            .iter_with_positions()
            .filter(|&(p2, c)| *c == '#' && test_relative_position(p1, p2))
        {
            let d = p2 - p1;
            // .#... p1 = (1,0)
            // ....# p2 = (4,1) d = (3,1)
            // .....
            // #.... p3 = (0, 3)
            // ...#. p4 = (3, 4)

            // pos = upper left, p2 = upper right,
            // p3 = lower left = (pos.x, pos.y + d.x)(aligned) = pos.x -d.y, pos.y + d.x
            let p3 = IVec2::new(p1.x - d.y, p1.y + d.x);
            // p4 = lower right = (pox.x + d.x, pos.y + d.x) (aligned) = p3.x -d.y, p3.y + d.x
            let p4 = IVec2::new(p3.x - d.y, p3.y + d.x);
            println!("test: {p1}, {p2}, {p3}, {p4}");

            // p3 and p4 must be `#`
            if let Some(lower_left) = grid.get(p3)
                && let Some(lower_right) = grid.get(p4)
                && *lower_left == '#'
                && *lower_right == '#'
            {
                // found a square
                count += 1;
                println!("square {count}: {p1}, {p2}, {p3}, {p4}");
            }
        }
    }
    Ok(count)
}

pub fn aoc_2026_03_a(input: &str) -> Result<usize, Box<dyn Error>> {
    count_sqares(input, true)
}

#[tracing::instrument]
pub fn aoc_2026_03_b(input: &str) -> Result<usize, Box<dyn Error>> {
    count_sqares(input, false)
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
    #[case(TEST_INPUT[7], 2)]
    #[case(TEST_INPUT[8], 5)]
    #[case(TEST_INPUT[9], 30)]
    fn aoc_2026_03_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_03_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_03_a() {
        assert_eq!(super::aoc_2026_03_a(super::INPUT).unwrap(), 334);
    }

    #[rstest]
    #[case(TEST_INPUT2[0], 1)]
    #[case(TEST_INPUT2[1], 1)]
    #[case(TEST_INPUT2[2], 1)]
    #[case(TEST_INPUT2[3], 1)]
    #[case(TEST_INPUT2[4], 6)]
    #[case(TEST_INPUT2[5], 6)]
    #[case(TEST_INPUT2[6], 5)]
    #[case(TEST_INPUT2[7], 196)]
    fn aoc_2026_03_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_03_b(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_03_b() {
        assert_eq!(super::aoc_2026_03_b(super::INPUT).unwrap(), 0);
    }

    const TEST_INPUT: &'static [&'static str] = &[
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

    const TEST_INPUT2: &'static [&'static str] = &[
        "#...#
         .....
         .....
         .....
         #...#",
        ".#...
         ....#
         .....
         #....
         ...#.",
        "..#..
         .....
         #...#
         .....
         ..#..",
        "....#..
         .......
         #......
         .......
         ......#
         .......
         ..#....",
        // These maps each contain 6 squares (four small squares, a medium square, and a large square):
        "#..#..#
         .......
         .......
         #..#..#
         .......
         .......
         #..#..#",
        "..#....
         ....#..
         .#....#
         ...#...
         #....#.
         ..#....
         ....#..",
        // This map contains 5 squares:
        "#.###
         .##.#
         ##.##
         .#.#.
         .##.#",
        // This map contains 196 squares:
        "#######
         #######
         #######
         #######
         #######
         #######
         #######",
    ];
}
