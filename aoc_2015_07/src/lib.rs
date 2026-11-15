// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2015/day/07
    Solution idea:
    reuse parts of 2024_24

    make dot from input:
  digraph G {
    // Graph attributes
    rankdir=LR; // Left-to-right layout
    bgcolor="#f9f9f9";
    label="AoC 2015 Day 07 Circuit";
    labelloc=top;
    fontsize=20;

    // Node defaults
    node [shape=box];

    // Edge defaults
    edge [color=gray, penwidth=2];

    // 123 -> x
    // 456 -> y
    // x AND y -> d
    // x OR y -> e
    // x LSHIFT 2 -> f
    // y RSHIFT 2 -> g
    // NOT x -> h
    // NOT y -> i


    123 [label="123", shape=oval, style=filled, fillcolor=lightblue];
    456 [label="456", shape=oval, style=filled, fillcolor=lightblue];

    "x and y" [style=filled, fillcolor=cyan];
    "x or y" [style=filled, fillcolor=yellow];
    "NOT x"  [style=filled, fillcolor=orange];
    "NOT y"  [style=filled, fillcolor=orange];

    123 -> x;
    456 -> y;

    x -> "x and y";
    y -> "x and y";
    "x and y" -> d;

    x -> "x or y";
    y -> "x or y";
    "x or y" -> e;

    x -> "LSHIFT 2"
    "LSHIFT 2" -> f

    y -> "RSHIFT 2"
    "RSHIFT 2" -> g

    x -> "NOT x"
    "NOT x" -> h

    y -> "NOT y"
    "NOT y" -> i

    }

    dot -Tpng circuit.dot -o circuit.png
*/
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, u32},
};
use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
enum Exp<'a> {
    Value(u32),
    Wire(&'a str),
}

impl<'a> Display for Exp<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Exp::Value(a) => write!(f, "{}", a),
            Exp::Wire(name) => write!(f, "{}", name),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
enum Gate<'a> {
    Input(Exp<'a>, Exp<'a>),
    And(Exp<'a>, Exp<'a>, Exp<'a>),
    Or(Exp<'a>, Exp<'a>, Exp<'a>),
    Xor(Exp<'a>, Exp<'a>, Exp<'a>),
    LShift(Exp<'a>, u32, Exp<'a>),
    RShift(Exp<'a>, u32, Exp<'a>),
    Not(Exp<'a>, Exp<'a>),
}

impl<'a> Display for Gate<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Gate::Input(v, w) => write!(f, "{} -> {}", v, w),
            Gate::And(a, b, w) => write!(f, "{} AND {} -> {}", a, b, w),
            Gate::Or(a, b, w) => write!(f, "{} OR {} -> {}", a, b, w),
            Gate::Xor(a, b, w) => write!(f, "{} XOR {} -> {}", a, b, w),
            Gate::LShift(a, s, w) => write!(f, "{} LSHIFT {} -> {}", a, s, w),
            Gate::RShift(a, s, w) => write!(f, "{} RSHIFT {} -> {}", a, s, w),
            Gate::Not(a, w) => write!(f, "NOT {} -> {}", a, w),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd)]
struct Wire<'a> {
    gate: Gate,
    // topological order
    order: u32,
    // rank/level in circuit
    rank: u32,
    // target_bit: &'a str,
}

fn exp(input: &str) -> IResult<&str, Exp<'_>> {
    alt((u32.map(Exp::Value), alpha1.map(Exp::Wire))).parse(input)
}

fn gate(input: &str) -> IResult<&str, Gate<'_>> {
    alt((
        // every line is one case. Pretty readable once you get used to it
        (exp, tag(" AND "), exp, tag(" -> "), exp).map(|(x, _, y, _, w)| Gate::And(x, y, w)),
        (exp, tag(" OR "), exp, tag(" -> "), exp).map(|(x, _, y, _, w)| Gate::Or(x, y, w)),
        (exp, tag(" XOR "), exp, tag(" -> "), exp).map(|(x, _, y, _, w)| Gate::Xor(x, y, w)),
        (exp, tag(" LSHIFT "), u32, tag(" -> "), exp).map(|(x, _, s, _, w)| Gate::LShift(x, s, w)),
        (exp, tag(" RSHIFT "), u32, tag(" -> "), exp).map(|(x, _, s, _, w)| Gate::RShift(x, s, w)),
        (tag("NOT "), exp, tag(" -> "), exp).map(|(_, x, _, w)| Gate::Not(x, w)),
        // must be last case or AB AND XY -> zz matches against it
        (exp, tag(" -> "), exp).map(|(val, _, w)| Gate::Input(val, w)),
    ))
    .parse(input)
}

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

    const TEST_INPUT: &str = "
123 -> x
456 -> y
x AND y -> d
x OR y -> e
x LSHIFT 2 -> f
y RSHIFT 2 -> g
NOT x -> h
NOT y -> i";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
