// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2015/day/04
    Solution idea:

*/

#[tracing::instrument]
pub fn aoc_2015_04_a(input: &str) -> usize {
    let input = input.trim();
    let prefix = "00000";

    (0..)
        .find(|n| {
            let mine = format!("{}{}", input, n);
            let result = md5::compute(mine.as_bytes());
            let md5_hex = format!("{:x}", result);
            &md5_hex[..5] == prefix
        })
        .unwrap()
}

#[tracing::instrument]
pub fn aoc_2015_04_b(input: &str) -> usize {
    let input = input.trim();
    let prefix = "000000";

    (0..)
        .find(|n| {
            let mine = format!("{}{}", input, n);
            let result = md5::compute(mine.as_bytes());
            let md5_hex = format!("{:x}", result);
            &md5_hex[..6] == prefix
        })
        .unwrap()
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case("abcdef", 609043)]
    #[case("pqrstuv", 1048970)]
    fn aoc_2015_04_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_04_a(input), expected);
    }

    #[test]
    fn aoc_2015_04_a() {
        assert_eq!(super::aoc_2015_04_a(super::INPUT), 254575);
    }

    #[test]
    fn aoc_2015_04_b() {
        assert_eq!(super::aoc_2015_04_b(super::INPUT), 1038736);
    }
}
