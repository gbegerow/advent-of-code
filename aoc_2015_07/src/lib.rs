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
    character::complete::{alpha1, line_ending, multispace0, u32},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::delimited,
};

use std::{
    collections::{BTreeMap, HashMap},
    error::Error,
    fmt::{Display, Formatter},
};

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

//
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
enum Source<'a> {
    Input(Exp<'a>),
    And(Exp<'a>, Exp<'a>),
    Or(Exp<'a>, Exp<'a>),
    Xor(Exp<'a>, Exp<'a>),
    LShift(Exp<'a>, u32),
    RShift(Exp<'a>, u32),
    Not(Exp<'a>),
}

impl<'a> Display for Source<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Source::Input(v) => write!(f, "{}", v),
            Source::And(a, b) => write!(f, "{} AND {}", a, b),
            Source::Or(a, b) => write!(f, "{} OR {}", a, b),
            Source::Xor(a, b) => write!(f, "{} XOR {}", a, b),
            Source::LShift(a, s) => write!(f, "{} LSHIFT {}", a, s),
            Source::RShift(a, s) => write!(f, "{} RSHIFT {}", a, s),
            Source::Not(a) => write!(f, "NOT {}", a),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
struct Gate<'a> {
    target: &'a str, // target first, so derive PartialOrd works
    source: Source<'a>,
}

impl<'a> Display for Gate<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} -> {}", self.source, self.target)
    }
}

type Circuit<'a> = BTreeMap<&'a str, Gate<'a>>;

// #[derive(Debug, Clone, PartialEq, Eq, PartialOrd)]
// struct Wire<'a> {
//     gate: Gate<'a>,
//     // topological order
//     order: u32,
//     // rank/level in circuit
//     rank: u32,
//     // target_bit: &'a str,
// }

fn exp(input: &str) -> IResult<&str, Exp<'_>> {
    alt((u32.map(Exp::Value), alpha1.map(Exp::Wire))).parse(input)
}

fn source(input: &str) -> IResult<&str, Source<'_>> {
    alt((
        // every line is one case. Pretty readable once you get used to it
        (exp, tag(" AND "), exp).map(|(x, _, y)| Source::And(x, y)),
        (exp, tag(" OR "), exp).map(|(x, _, y)| Source::Or(x, y)),
        (exp, tag(" XOR "), exp).map(|(x, _, y)| Source::Xor(x, y)),
        (exp, tag(" LSHIFT "), u32).map(|(x, _, s)| Source::LShift(x, s)),
        (exp, tag(" RSHIFT "), u32).map(|(x, _, s)| Source::RShift(x, s)),
        (tag("NOT "), exp).map(|(_, x)| Source::Not(x)),
        // must be last case or AB AND XY -> zz matches against it
        (exp).map(|val| Source::Input(val)),
    ))
    .parse(input)
}

fn gate(input: &str) -> IResult<&str, Gate<'_>> {
    (source, tag(" -> "), alpha1)
        .map(|(s, _, name)| Gate {
            target: name,
            source: s,
        })
        .parse(input)
}

// BTreeMap name -> Gate
fn parse(input: &str) -> IResult<&str, Circuit<'_>> {
    all_consuming(delimited(
        multispace0,
        separated_list1(line_ending, gate),
        multispace0,
    ))
    .map(|gates| gates.into_iter().map(|g| (g.target, g)).collect())
    .parse(input)
}

// fn eval(circuit: &'a Circuit) -> HashMap<&'a str, u32> {
//     let mut values: HashMap<_, _> = circuit.keys().map(|&k| (k, 0)).collect();
//
//     // Do we go down from input (topological) or up from leave?
//     // How to find leaves? topological sort from input :-) or recursiv up
//     let inputs = circuit
//         .values()
//         .filter(|g| match g.source {
//             Source::Input(_) => true,
//             _ => false,
//         })
//         .map(|g| g.target)
//         .clone()
//         .collect();
//
//     return values;
// }

#[derive(Debug)]
enum EvalError {
    UnknownNode(String),
}

impl Display for EvalError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            EvalError::UnknownNode(name) => write!(f, "Unbekannter Knoten: {}", name),
        }
    }
}

impl std::error::Error for EvalError {}

type EvalResult<T> = std::result::Result<T, EvalError>;

fn eval_exp<'a>(
    node: Exp<'a>,
    circuit: &Circuit<'a>,
    known_values: &mut HashMap<&'a str, u32>,
) -> EvalResult<u32> {
    match node {
        Exp::Value(v) => Ok(v),
        Exp::Wire(w) => eval_wire(w, circuit, known_values),
    }
}

fn eval_wire<'a>(
    node: &'a str,
    circuit: &Circuit<'a>,
    known_values: &mut HashMap<&'a str, u32>,
) -> EvalResult<u32> {
    // early exit if already known
    if let Some(&known) = known_values.get(node) {
        return Ok(known);
    }

    // is it a valid gate?
    let gate = circuit
        .get(node)
        .ok_or_else(|| EvalError::UnknownNode(node.to_string()))?;

    // eval source, route errors with ?, watch out for u16 overflow
    let value = match gate.source {
        Source::Input(exp) => eval_exp(exp, circuit, known_values),
        Source::And(a, b) => {
            let a = eval_exp(a, circuit, known_values)?;
            let b = eval_exp(b, circuit, known_values)?;
            Ok(a & b)
        }
        Source::Or(a, b) => {
            let a = eval_exp(a, circuit, known_values)?;
            let b = eval_exp(b, circuit, known_values)?;
            Ok(a | b)
        }
        Source::Xor(a, b) => {
            let a = eval_exp(a, circuit, known_values)?;
            let b = eval_exp(b, circuit, known_values)?;
            Ok(a ^ b)
        }
        Source::LShift(exp, s) => {
            eval_exp(exp, circuit, known_values).map(|v| (v << s) & u16::MAX as u32)
        }
        Source::RShift(exp, s) => {
            eval_exp(exp, circuit, known_values).map(|v| (v >> s) & u16::MAX as u32)
        }
        Source::Not(exp) => eval_exp(exp, circuit, known_values).map(|v| (!v) & u16::MAX as u32),
    };

    if let Ok(v) = value {
        known_values.insert(node, v);
    }

    value
}

fn eval<'a>(node: &'a str, circuit: &Circuit<'a>) -> EvalResult<u32> {
    let mut known_values: HashMap<&'a str, u32> = HashMap::with_capacity(circuit.len());
    eval_wire(node, &circuit, &mut known_values)
}

#[tracing::instrument]
pub fn aoc_2015_07_a<'a>(
    input: &'a str,
    node: &'a str,
) -> std::result::Result<u32, Box<dyn Error>> {
    let (_, circuit) = parse(input).map_err(|e| e.to_owned())?;
    Ok(eval(node, &circuit)?)
}

#[tracing::instrument]
pub fn aoc_2015_07_b<'a>(
    input: &'a str,
    node: &'a str,
) -> std::result::Result<u32, Box<dyn Error>> {
    let (_, mut circuit) = parse(input).map_err(|e| e.to_owned())?;

    // set wire "b" to the original value of task a
    circuit.entry("b").and_modify(|e| {
        *e = Gate {
            target: "b",
            source: Source::Input(Exp::Value(16076)),
        }
    });

    Ok(eval(node, &circuit)?)
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, "x", 123)]
    #[case(TEST_INPUT, "y", 456)]
    #[case(TEST_INPUT, "d", 72)]
    #[case(TEST_INPUT, "e", 507)]
    #[case(TEST_INPUT, "f", 492)]
    #[case(TEST_INPUT, "g", 114)]
    #[case(TEST_INPUT, "h", 65412)]
    #[case(TEST_INPUT, "i", 65079)]
    fn aoc_2015_07_a_example(#[case] input: &str, #[case] node: &str, #[case] expected: u32) {
        assert_eq!(super::aoc_2015_07_a(input, node).unwrap(), expected);
    }

    #[test]
    fn aoc_2015_07_a() {
        assert_eq!(super::aoc_2015_07_a(super::INPUT, "a").unwrap(), 16076);
    }

    #[test]
    fn aoc_2015_07_b() {
        assert_eq!(super::aoc_2015_07_b(super::INPUT, "a").unwrap(), 2797);
    }

    #[rstest]
    #[case(TEST_INPUT, 8)]
    fn parse_should(#[case] input: &str, #[case] expected_count: usize) {
        let result = super::parse(input);
        assert!(result.is_ok());
        let tree = result.unwrap().1;
        println!("Tree: {:?}", tree);

        assert_eq!(tree.len(), expected_count);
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
