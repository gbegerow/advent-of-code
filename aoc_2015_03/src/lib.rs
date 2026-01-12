// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2015/day/03
    Solution idea:

*/
use ahash::{HashSet,HashSetExt,HashMap,HashMapExt};
use glam::IVec2;

fn parse(input: &str) -> Vec<IVec2> {
    input.trim().chars().map(|c| match c {
        '^' => IVec2::new(0, 1),
        'v' => IVec2::new(0, -1),
        '>' => IVec2::new(1, 0),
        '<' => IVec2::new(-1, 0),
        _ => IVec2::ZERO,
    }).collect()
}

#[tracing::instrument]
pub fn aoc_2015_03_a(input: &str) -> usize {
    let directions = parse(input);

    let mut position = IVec2::ZERO;
    let mut visited: HashSet<IVec2> = HashSet::new();
    visited.insert(position);
    for dir in directions {
        position += dir;
        visited.insert(position);
    }
    
    visited.len()
}

#[tracing::instrument]
pub fn aoc_2015_03_b(input: &str) -> usize {
     let directions = parse(input);

    let mut positions = (IVec2::ZERO, IVec2::ZERO);
    let mut visited: HashMap<IVec2, usize> = HashMap::with_capacity(1024*8);
    visited.insert(IVec2::ZERO, 2); // both visit starting position
    for dir in directions.chunks(2) {

        positions.0 += dir[0];
        positions.1 += dir[1];

        // use bitmask to track visits
        *visited.entry(positions.0).or_default() |= 1;
        *visited.entry(positions.1).or_default() |= 2;
    }
    
    visited.len()
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2015_03_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_03_a(input), expected);
    }

    #[test]
    fn aoc_2015_03_a() {
        assert_eq!(super::aoc_2015_03_a(super::INPUT), 2081);
    }

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2015_03_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_03_b(input), expected);
    }

    #[test]
    fn aoc_2015_03_b() {
        assert_eq!(super::aoc_2015_03_b(super::INPUT), 0);
    }

    const TEST_INPUT: &str = "";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
