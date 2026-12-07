// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/07
    Solution idea:

*/
// use aoc_utils::grid::Grid;
use foldhash::{HashMap, HashMapExt};
use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, i32, line_ending, multispace0},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use std::{error::Error, io};

#[derive(Debug, Clone, Copy)]
enum ExpressionType<'a> {
    At(IVec2),
    From(IVec2, &'a str),
    Between(&'a str, &'a str),
}

#[derive(Debug, Clone, Copy)]
struct Expression<'a> {
    id: &'a str,
    exp: ExpressionType<'a>,
}

impl<'a> Expression<'a> {
    fn at(id: &'a str, p: IVec2) -> Self {
        Expression {
            id,
            exp: ExpressionType::At(p),
        }
    }
    fn from(id: &'a str, p: IVec2, a: &'a str) -> Self {
        Expression {
            id,
            exp: ExpressionType::From(p, a),
        }
    }
    fn between(id: &'a str, a: &'a str, b: &'a str) -> Self {
        Expression {
            id,
            exp: ExpressionType::Between(a, b),
        }
    }
}

type ExpressionTree<'a> = HashMap<&'a str, Expression<'a>>;

fn eval_all<'a>(expressions: &ExpressionTree<'a>) -> HashMap<&'a str, IVec2> {
    let mut cache = HashMap::new();

    for &id in expressions.keys() {
        eval_cached(id, expressions, &mut cache);
    }
    cache
}

fn eval(id: &str, expressions: &ExpressionTree<'_>) -> Option<IVec2> {
    let mut cache = HashMap::new();

    eval_cached(id, expressions, &mut cache)
}

fn eval_cached<'a>(
    id: &'a str,
    expressions: &ExpressionTree<'a>,
    cache: &mut HashMap<&'a str, IVec2>,
) -> Option<IVec2> {
    if let Some(p) = cache.get(id) {
        return Some(*p);
    }
    let expr = expressions.get(id)?;

    let value = match &expr.exp {
        ExpressionType::At(p) => *p,
        ExpressionType::From(offset, a) => eval_cached(a, expressions, cache)? + *offset,
        ExpressionType::Between(a, b) => {
            let p1 = eval_cached(a, expressions, cache)?;
            let p2 = eval_cached(b, expressions, cache)?;
            IVec2::new(p1.x.midpoint(p2.x), p1.y.midpoint(p2.y))
        }
    };
    cache.insert(id, value);
    Some(value)
}

fn ivec(input: &str) -> IResult<&str, IVec2> {
    separated_pair(i32, tag(","), i32)
        .map(|(x, y)| IVec2::new(x, y))
        .parse(input)
}

fn expression(input: &str) -> IResult<&str, Expression<'_>> {
    preceded(
        multispace0,
        alt((
            (alpha1, tag(" is between "), alpha1, tag(" and "), alpha1)
                .map(|(id, _, a, _, b)| Expression::between(id, a, b)), // SHOVEL is between F and C
            (alpha1, tag(" is at "), ivec).map(|(id, _, p)| Expression::at(id, p)), // F is at 9960,13817
            (alpha1, tag(" is "), ivec, tag(" from "), alpha1)
                .map(|(id, _, p, _, a)| Expression::from(id, p, a)), // C is -91,+60 from D
        )),
    )
    .parse(input)
}

fn parse(input: &str) -> IResult<&str, ExpressionTree<'_>> {
    all_consuming(delimited(
        multispace0,
        separated_list1(line_ending, expression),
        multispace0,
    ))
    .map(|exps| exps.into_iter().map(|e| (e.id, e)).collect())
    .parse(input)
}

fn render_svg(items: &HashMap<&str, IVec2>, min: IVec2, max: IVec2) -> io::Result<()> {
    let mut svg = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
 <svg width="1000" height="1000" viewBox="{} {} {} {}" xmlns="http://www.w3.org/2000/svg">
 <style>
   circle {{ fill: red; cursor: pointer; }}
   circle:hover {{ fill: blue; }}
 </style>
 "#,
        min.x,
        min.y,
        max.x - min.x + 100, // width + padding
        max.y - min.y + 100  // height + padding
    );

    for (id, IVec2 { x, y }) in items {
        svg.push_str(&format!(
            r#"<circle cx="{x}" cy="{y}" r="4" fill="red" /><title>{x},{y}</title>
            <text x="{}" y="{}" font-family="sans-serif" font-size="12">{id}</text>"#,
            x + 6,
            y + 4
        ));
    }
    svg.push_str("</svg>");

    std::fs::write("output.svg", svg)
}

#[tracing::instrument]
pub fn aoc_2026_07_a(input: &str) -> std::result::Result<IVec2, Box<dyn Error + '_>> {
    let (_, expressions) = parse(input)?;
    Ok(eval("SHOVEL", &expressions).expect("SHOVEL not found"))
}

#[tracing::instrument]
pub fn aoc_2026_07_b(input: &str) -> std::result::Result<IVec2, Box<dyn Error + '_>> {
    let (_, expressions) = parse(input)?;
    // they buried it under a **giant** X
    // there is no "X"
    // Ok(eval("X", &exps).expect("X not found"))

    // calculate all positions, render and look for a giant x
    let positions = eval_all(&expressions);

    let (min, max) = positions
        .values()
        .fold((IVec2::MAX, IVec2::MIN), |accu, p| {
            let (min, max) = accu;
            (
                IVec2::new(min.x.min(p.x), min.y.min(p.y)),
                IVec2::new(max.x.max(p.x), max.y.max(p.y)),
            )
        });

    // render for sanity control. No x to be seen, might be resolution problem
    render_svg(&positions, min, max)?;

    // programatic: check slope for cluster of 5 points? Do we need long lines aka more points? Is the center of the X part of positions?
    Ok(IVec2::ZERO)
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use glam::IVec2;
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, IVec2::new(10185, 13797))]
    fn aoc_2026_07_a_example(#[case] input: &str, #[case] expected: IVec2) {
        assert_eq!(super::aoc_2026_07_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_07_a() {
        assert_eq!(
            super::aoc_2026_07_a(super::INPUT).unwrap(),
            IVec2::new(10185, 13797)
        );
    }

    // #[rstest]
    // #[case(TEST_INPUT, 0)]
    // fn aoc_2026_07_b_example(#[case] input: &str, #[case] expected: usize) {
    //     assert_eq!(super::aoc_2026_07_b(input).unwrap(), expected);
    // }

    #[test]
    fn aoc_2026_07_b() {
        assert_eq!(super::aoc_2026_07_b(super::INPUT).unwrap(), IVec2::ZERO);
    }

    const TEST_INPUT: &str = "
    A is at 10606,13707
    B is +17,-161 from A
    C is -91,+60 from D
    E is at 10379,13888
    G is +0,-0 from H
    SHOVEL is between F and C
    F is at 9960,13817
    D is between E and B
    ";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
