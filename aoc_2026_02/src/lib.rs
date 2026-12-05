// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/02
    Solution idea:

*/
use foldhash::{HashMap, HashMapExt};
use std::error::Error;

use tracing::dispatcher;

const WAYPOINTS: &str = "roygbv";

struct DistanceMatrix {
    distances: HashMap<(u8, u8), usize>,
}
//   roygbv
// r 612345
// o 561234
// y 456123
// g 345612
// b 234561
// v 123456

impl DistanceMatrix {
    fn new(waypoints: &str) -> Self {
        let width = waypoints.len();

        let mut distances = HashMap::with_capacity(width * width);
        let mut i = width;
        for &x in waypoints.as_bytes() {
            let mut d = i;
            i -= 1;

            for &y in waypoints.as_bytes() {
                distances.insert((x, y), d);
                d = if d == width { 1 } else { d + 1 };
            }
        }

        Self { distances }
    }

    fn get(&self, current: u8, jumpto: u8) -> Option<&usize> {
        self.distances.get(&(current, jumpto))
    }
}

fn walk(code: &[u8], distances: &DistanceMatrix) -> usize {
    let mut distance = 0;

    let mut current = b'r';

    for jumpto in code {
        if let Some(d) = distances.get(current, *jumpto) {
            distance += d;
            current = *jumpto;
        }
    }
    distance
}

#[tracing::instrument]
pub fn aoc_2026_02_a(input: &str) -> Result<usize, Box<dyn Error>> {
    let code = input.trim().as_bytes();
    let distances = DistanceMatrix::new(WAYPOINTS);

    Ok(walk(code, &distances))
}

#[tracing::instrument]
pub fn aoc_2026_02_b(input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    let distances = DistanceMatrix::new(WAYPOINTS);

    // optimize code
    //  start with 'r' -> 'r' (max distance), then 'r' -> 'v' .. 'v' -> 'b'
    let mut code = input
        .trim()
        .as_bytes()
        .iter()
        .map(|c| *c)
        .collect::<Vec<_>>();
    // just hardcode the sort order.
    // Could be build by start wirh r, then code with max distance which is not used yet
    code.sort_unstable_by_key(|c| match c {
        b'r' => 0,
        b'v' => 1,
        b'b' => 2,
        b'g' => 3,
        b'y' => 4,
        b'o' => 5,
        _ => unreachable!(),
    });

    Ok(walk(code.as_slice(), &distances))
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn aoc_2026_02_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_02_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_02_a() {
        assert_eq!(super::aoc_2026_02_a(super::INPUT).unwrap(), 3926);
    }

    #[rstest]
    #[case("rybryb", 32)]
    fn aoc_2026_02_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_02_b(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_02_b() {
        assert_eq!(super::aoc_2026_02_b(super::INPUT).unwrap(), 6259);
    }
}
