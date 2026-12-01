// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/01
    Solution idea:

*/

use std::{collections::HashMap, error::Error, num::ParseIntError, result::Result};

fn get_sorted_by_frequency(input: &str) -> Result<Vec<(u16, u16)>, ParseIntError> {
    let mut histogram: HashMap<u16, u16> = HashMap::with_capacity(1000);
    for i in input.trim().lines().map(|l| l.trim().parse::<u16>()) {
        let key: u16 = i?;
        histogram
            .entry(key)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut sorted = histogram.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>();
    // sort ascending
    sorted.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    Ok(sorted)
}

#[tracing::instrument]
pub fn aoc_2026_01_a(input: &str) -> Result<usize, Box<dyn Error>> {
    let sorted = get_sorted_by_frequency(input)?;

    Ok(sorted.iter().take(3).map(|(k, _v)| *k as usize).product())
}

#[tracing::instrument]
pub fn aoc_2026_01_b(input: &str) -> Result<usize, Box<dyn Error>> {
    let sorted = get_sorted_by_frequency(input)?;

    Ok(sorted
        .iter()
        .rev()
        .take(3)
        .map(|(k, _v)| *k as usize)
        .product())
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, 186276)]
    fn aoc_2026_01_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_01_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_01_a() {
        assert_eq!(super::aoc_2026_01_a(super::INPUT).unwrap(), 30132480);
    }

    #[rstest]
    #[case(TEST_INPUT, 193050)]
    fn aoc_2026_01_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_01_b(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_01_b() {
        assert_eq!(super::aoc_2026_01_b(super::INPUT).unwrap(), 0);
    }

    const TEST_INPUT: &str = "
    57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
