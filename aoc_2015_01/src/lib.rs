// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2015/day/01
    Solution idea:

*/

#[tracing::instrument]
pub fn aoc_2015_01_a(input: &str) -> i64 {
    input.trim().chars().fold(0i64, |acc, c| match c {
        '(' => acc + 1,
        ')' => acc - 1,
        _ => acc,
    })
}

#[tracing::instrument]
pub fn aoc_2015_01_b(input: &str) -> usize {
    let mut current_floor = 0i64;
    for  (index, char) in input
        .trim()
        .chars()
        .enumerate()
        {
             let next_pos = match char {
                '(' => current_floor + 1,
                ')' => current_floor - 1,
                _ => current_floor,
            };

            if next_pos == -1 {
                return index + 1;
            }
            current_floor = next_pos;
        }
    unreachable!()
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2015_01_a_example(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(super::aoc_2015_01_a(input), expected);
    }

    #[test]
    fn aoc_2015_01_a() {
        assert_eq!(super::aoc_2015_01_a(super::INPUT), 280);
    }

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2015_01_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_01_b(input), expected);
    }

    #[test]
    fn aoc_2015_01_b() {
        assert_eq!(super::aoc_2015_01_b(super::INPUT), 1797);
    }

    const TEST_INPUT: &str = "";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
