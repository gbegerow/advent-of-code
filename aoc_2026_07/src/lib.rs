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
use tracing::warn;

#[derive(Debug, Clone, Copy)]
enum ExpressionType<'a> {
    At(IVec2),
    From(IVec2, &'a str),
    Between(&'a str, &'a str),
    Mirrored(&'a str, &'a str),
}

#[derive(Debug, Clone)]
struct Expression<'a> {
    id: &'a str,
    // allow multiple expressiontypes per id
    exp: Vec<ExpressionType<'a>>,
}

impl<'a> Expression<'a> {
    fn at(id: &'a str, p: IVec2) -> Self {
        Expression {
            id,
            exp: vec![ExpressionType::At(p)],
        }
    }
    fn from(id: &'a str, p: IVec2, a: &'a str) -> Self {
        Expression {
            id,
            exp: vec![ExpressionType::From(p, a)],
        }
    }
    fn between(id: &'a str, a: &'a str, b: &'a str) -> Self {
        Expression {
            id,
            exp: vec![ExpressionType::Between(a, b)],
        }
    }
    fn mirrored(id: &'a str, pivot: &'a str, other_side: &'a str) -> Self {
        Expression {
            id,
            exp: vec![ExpressionType::Mirrored(pivot, other_side)],
        }
    }
}

type ExpressionTree<'a> = HashMap<&'a str, Expression<'a>>;

fn eval_all<'a>(expressions: &ExpressionTree<'a>) -> HashMap<&'a str, IVec2> {
    let mut cache = HashMap::new();
    let mut current = Vec::new();

    for _ in 1..5 {
        for &id in expressions.keys() {
            if let Some(_pos) = eval_cached(id, expressions, &mut cache, &mut current) {
            } else {
                warn!("Could not evaluate {id}");
            };
        }
    }
    cache
}

fn eval(id: &str, expressions: &ExpressionTree<'_>) -> Option<IVec2> {
    let mut cache = HashMap::new();
    let mut current = Vec::new();

    eval_cached(id, expressions, &mut cache, &mut current)
}

fn eval_cached<'a>(
    id: &'a str,
    expressions: &ExpressionTree<'a>,
    cache: &mut HashMap<&'a str, IVec2>,
    current: &mut Vec<&'a str>,
) -> Option<IVec2> {
    // local function for evaluation so we still can use ?
    fn eval_single_expression<'a>(
        exp: &ExpressionType<'a>,
        expressions: &ExpressionTree<'a>,
        cache: &mut HashMap<&'a str, IVec2>,
        current: &mut Vec<&'a str>,
    ) -> Option<IVec2> {
        match exp {
            ExpressionType::At(p) => Some(*p),
            ExpressionType::From(offset, a) => {
                let a_pos = eval_cached(a, expressions, cache, current)?;
                Some(a_pos + offset)
            }
            ExpressionType::Between(a, b) => {
                let p1 = eval_cached(a, expressions, cache, current)?;
                let p2 = eval_cached(b, expressions, cache, current)?;
                Some(IVec2::new(p1.x.midpoint(p2.x), p1.y.midpoint(p2.y)))
            }
            ExpressionType::Mirrored(pivot, other) => {
                let pivot_pos = eval_cached(pivot, expressions, cache, current)?;
                let other_pos = eval_cached(other, expressions, cache, current)?;

                // x.....pivot.....other
                let d = other_pos - pivot_pos;
                let p = pivot_pos - d;
                Some(p)
            }
        }
    }

    // Check cache first
    if let Some(p) = cache.get(id) {
        return Some(*p);
    }

    // Loop prevention, is this id already queried?
    if current.contains(&id) {
        warn!("Loop detected for {id}");
        return None;
    };
    current.push(id);

    // get the expression
    let expr = expressions.get(id)?;

    // check every rule if it is resolvable and take the first value
    for exp in &expr.exp {
        if let Some(value) = eval_single_expression(&exp, expressions, cache, current) {
            cache.insert(id, value);
            if let Some(i) = current.pop()
                && i == id
            {
                return Some(value);
            } else {
                panic!("Id {id} expected")
            }
        }
    }
    None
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

fn add_alternate_rules(expressions: &mut ExpressionTree) {
    let mut alternates = Vec::new();
    // we need to support multiple rules for an id
    // we can deduce expressions from other expressions
    for Expression { id, exp: expr } in expressions.values() {
        for exp in expr {
            match exp {
                ExpressionType::From(offset, a) => {
                    alternates.push(Expression::from(a, -offset, id));
                }
                ExpressionType::Between(a, b) => {
                    // id is the pivot, any of the other can be found
                    alternates.push(Expression::mirrored(a, id, b));
                    alternates.push(Expression::mirrored(b, id, a));
                }
                _ => { /* ignrore at and mirrored */ }
            };
        }
    }

    println!(
        "expressions: {}, alternates: {}",
        expressions.len(),
        alternates.len()
    );
    // add the new rules
    for expression in alternates {
        let target = expression.id;
        let [ex, ..] = &expression.exp.as_slice() else {
            panic!("invalid expression without expressiontype")
        };
        expressions
            .entry(target)
            .and_modify(|e| e.exp.push(*ex))
            .or_insert(Expression {
                id: target,
                exp: vec![*ex],
            });
    }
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
            r#"<circle cx="{x}" cy="{y}" r="4" fill="red" ><title>{id}: {x},{y}</title></circle>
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
    let (_, mut expressions) = parse(input)?;
    // they buried it under a **giant** X
    // there is no "X"
    // Ok(eval("X", &exps).expect("X not found"))

    add_alternate_rules(&mut expressions);

    // calculate all positions, render and look for a giant x
    // no X anywhere
    let positions = eval_all(&expressions);
    // println!("{:?}", &positions);

    println!(
        "expressions: {}, positions: {}",
        expressions.len(),
        positions.len()
    );
    // expressions: 625, positions: 235

    let (min, max) = positions
        .values()
        .fold((IVec2::MAX, IVec2::MIN), |accu, p| {
            let (min, max) = accu;
            (
                IVec2::new(min.x.min(p.x), min.y.min(p.y)),
                IVec2::new(max.x.max(p.x), max.y.max(p.y)),
            )
        });

    // render for sanity control. No x to be seen, might be resolution problem?
    render_svg(&positions, min, max)?;

    // programatic: check slope for cluster of 5 points? Do we need long lines aka more points? Is the center of the X part of positions?

    // BH is between X and QDFJQ
    // can we deduce X if we know BH and QDFJQ? yes, vector from BH to QDFJQ mirrored
    // C is -91,+60 from D
    // also means D is +91,-60 from C
    // on parse insert the alternate instructions, need "X is mirrored of QDFJQ on BH"  x = BH - (QDFJQ - BH) (?)

    Ok(IVec2::new(-1, -1))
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
