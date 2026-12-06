// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/05
    Solution idea:
<<<<<<< HEAD
    BFS, Start 0, apply every op
    Memoiz result
    Sum of set level 3 result
*/
use foldhash::{HashSet, HashSetExt};
use regex::Regex;
use std::{collections::VecDeque, error::Error};

#[derive(Debug, Clone, Copy)]
enum Op {
    Append(usize),         // [A]
    Multiply(usize),       // [*A]:
    Divide(usize),         // [/A]:
    Replace(usize, usize), // [A->B]
    Octal,                 // [oct]:
    Backspace,             // [bksp]:
}

fn apply(accu: usize, op: &Op) -> usize {
    match op {
        Op::Append(a) => accu * 10 + a,
        Op::Multiply(a) => accu * a,
        Op::Divide(a) => accu / a,
        Op::Replace(a, b) => {
            let a = a.to_string();
            let b = b.to_string();
            let s = accu.to_string().replace(a.as_str(), b.as_str());
            s.parse().unwrap()
        }
        Op::Octal => format!("{accu:o}").parse().unwrap(),
        Op::Backspace => {
            if accu > 9 {
                accu / 10
            } else {
                0
            }
        }
    }
}

fn apply_all(accu: usize, ops: &[Op]) -> Vec<usize> {
    ops.iter().map(|op| apply(accu, op)).collect()
}

fn parse(input: &str) -> Vec<Op> {
    let rx = Regex::new(
        r"(?x)\[(
            (?<append>\d)
            |\*(?<multiply>\d)
            | /(?<divide>[1-9]) # no divde by 0
            | (?<replace>\d)->(?<with>\d)
            | (?<octal>\b)oct
            | (?<backspace>\b)bksp
        )\]",
    )
    .unwrap();
    rx.captures_iter(input)
        .filter_map(|caps| {
            // Some(usize) if name matches, else None
            let num = |name| caps.name(name)?.as_str().parse().ok();
            // Option chane
            num("append")
                .map(Op::Append)
                .or_else(|| num("multiply").map(Op::Multiply))
                .or_else(|| num("divide").map(Op::Divide))
                .or_else(|| Some(Op::Replace(num("replace")?, num("with")?)))
                .or_else(|| caps.name("octal").map(|_| Op::Octal))
                .or_else(|| caps.name("backspace").map(|_| Op::Backspace))
        })
        .collect()
}

fn calculate(input: &str, max_level: usize) -> std::result::Result<usize, Box<dyn Error>> {
    let ops = parse(input);
    let mut to_calculate = HashSet::with_capacity(1000);
    let mut results = HashSet::with_capacity(200);

    // do BFS with memoization
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((level, accu)) = queue.pop_front() {
        if to_calculate.insert(accu) {
            // result not calculated yet?
            for res in apply_all(accu, &ops) {
                // ignore button pushes if value is too big
                if res >= 10000 {
                    continue;
                }
                // record the calculated value
                results.insert(res);
                // did we reach maximum button pushes
                if level < max_level {
                    queue.push_back((level + 1, res));
                }
            }
        }
    }

    // let mut values = results.iter().collect::<Vec<_>>();
    // values.sort();
    // dbg!(&values);

    Ok(results.iter().sum())
}

#[tracing::instrument]
pub fn aoc_2026_05_a(input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    calculate(input, 2)
}

#[tracing::instrument]
pub fn aoc_2026_05_b(input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    calculate(input, 99)
=======

*/
// use aoc_utils::grid::Grid;
use std::{error::Error, num::ParseIntError, result::Result};

#[tracing::instrument]
pub fn aoc_2026_05_a(input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    //
    // let grid = input.parse::<Grid<char>>().expect("valid grid");
    // let x =input.trim().lines().map(|l| .... )
    // for line in input.trim().lines() {
    //     //
    // }
    Ok(0)
}

#[tracing::instrument]
pub fn aoc_2026_05_b(_input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    // -> std::result::Result<usize, Box<dyn Error>>
    Ok(0)
>>>>>>> a8c43c3e413c82a4f565f8993c4863ec2a88be0c
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
<<<<<<< HEAD
    #[case(TEST_INPUT, 4268)]
=======
    #[case(TEST_INPUT, 0)]
>>>>>>> a8c43c3e413c82a4f565f8993c4863ec2a88be0c
    fn aoc_2026_05_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_05_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_05_a() {
<<<<<<< HEAD
        assert_eq!(super::aoc_2026_05_a(super::INPUT).unwrap(), 21505);
    }

    #[rstest]
    #[case(TEST_INPUT, 35332647)]
=======
        assert_eq!(super::aoc_2026_05_a(super::INPUT).unwrap(), 0);
    }

    #[rstest]
    #[case(TEST_INPUT, 0)]
>>>>>>> a8c43c3e413c82a4f565f8993c4863ec2a88be0c
    fn aoc_2026_05_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_05_b(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_05_b() {
<<<<<<< HEAD
        assert_eq!(super::aoc_2026_05_b(super::INPUT).unwrap(), 39105514);
    }

    #[rstest]
    #[case("[9] ", 0, 9)]
    #[case("[9] ", 1, 19)]
    #[case("[*9] ", 0, 0)]
    #[case("[*9] ", 2, 18)]
    #[case("[/2] ", 0, 0)]
    #[case("[/2] ", 10, 5)]
    #[case("[/2] ", 11, 5)]
    #[case("[/2] ", 12, 6)]
    #[case("[1->9] ", 0, 0)]
    #[case("[1->9] ", 219, 299)]
    #[case("[oct] ", 0, 0)]
    #[case("[oct] ", 123, 173)]
    #[case("[bksp]", 0, 0)]
    #[case("[bksp]", 21, 2)]
    fn apply_once_should(#[case] input: &str, #[case] accu: usize, #[case] expected: usize) {
        let ops = super::parse(input);
        let op = ops.iter().next().unwrap();
        assert_eq!(super::apply(accu, op), expected)
    }

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
=======
        assert_eq!(super::aoc_2026_05_b(super::INPUT).unwrap(), 0);
    }

    const TEST_INPUT: &str = "";
>>>>>>> a8c43c3e413c82a4f565f8993c4863ec2a88be0c

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
