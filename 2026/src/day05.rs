mod util;

use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, multispace1, one_of},
    combinator::{all_consuming, map, value},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use std::{collections::HashSet, error::Error, io::BufRead};
use util::{aoc::AoCDay, input::get_reader};

const ID: &str = "day05";
type Input = Vec<Op>;
type Output = usize;

struct Day {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Op {
    fn apply(self, input: usize) -> usize {
        match self {
            Op::Append(d) => {
                let r = input * 10 + d;
                if r > 9999 { input } else { r }
            }
            Op::Mul(d) => {
                let r = input * d;
                if r > 9999 { input } else { r }
            }
            Op::Div(d) => input / d,
            Op::Backspace => input / 10,
            Op::Replace(a, b) => input
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap_or(input),
            Op::Octal => {
                let r = format!("{:o}", input).parse().unwrap_or(input);
                if r > 9999 { input } else { r }
            }
        }
    }
}

fn digit(i: &str) -> IResult<&str, usize> {
    map(one_of("0123456789"), |c| c.to_digit(10).unwrap() as usize).parse(i)
}

fn op(i: &str) -> IResult<&str, Op> {
    delimited(
        char('['),
        alt((
            value(Op::Backspace, tag("bksp")),
            value(Op::Octal, tag("oct")),
            map(separated_pair(digit, tag("->"), digit), |(a, b)| {
                Op::Replace(a, b)
            }),
            map(preceded(char('*'), digit), Op::Mul),
            map(preceded(char('/'), digit), Op::Div),
            map(digit, Op::Append),
        )),
        char(']'),
    )
    .parse(i)
}

fn parse_input_line(line: &str) -> Result<Vec<Op>, String> {
    all_consuming(separated_list1(multispace1, op))
        .parse(line)
        .map(|(_, ops)| ops)
        .map_err(|e| e.to_string()) // Simple string error to fix "cannot return value referencing local variable `line`"
}

impl AoCDay<Input, Output> for Day {
    fn parse_input(&self, id: &str) -> Result<Input, Box<dyn Error>> {
        Ok(parse_input_line(
            &get_reader(id)?.lines().next().ok_or("No line found")??,
        )?)
    }

    fn part1(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        Ok(input
            .iter()
            .map(|o| vec![o])
            .chain(
                input
                    .iter()
                    .cartesian_product(input.iter())
                    .map(|(a, b)| vec![a, b]),
            )
            .chain(
                input
                    .iter()
                    .cartesian_product(input.iter())
                    .cartesian_product(input.iter())
                    .map(|((a, b), c)| vec![a, b, c]),
            )
            .map(|ops| ops.iter().fold(0, |input, op| op.apply(input)))
            .collect::<HashSet<usize>>()
            .iter()
            .sum())
    }

    fn part2(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        let mut seen = HashSet::<usize>::new();
        seen.insert(0);
        rec_apply(0, input, &mut seen);
        Ok(seen.iter().sum())
    }
}

fn rec_apply(i: usize, ops: &Input, seen: &mut HashSet<usize>) {
    for op in ops {
        let new_i = op.apply(i);
        if seen.insert(new_i) {
            rec_apply(new_i, ops, seen);
        }
    }
}

fn main() {
    Day {}.run(ID);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ops() {
        assert_eq!(Op::Append(3).apply(0), 3);
        assert_eq!(Op::Append(3).apply(3), 33);
        assert_eq!(Op::Mul(11).apply(0), 0);
        assert_eq!(Op::Mul(11).apply(123), 1353);
        assert_eq!(Op::Div(7).apply(118), 16);
        assert_eq!(Op::Div(7).apply(16), 2);
        assert_eq!(Op::Replace(1, 8).apply(101), 808);
        assert_eq!(Op::Replace(0, 8).apply(0), 8);
        assert_eq!(Op::Octal.apply(123), 173);
        assert_eq!(Op::Octal.apply(173), 255);
        assert_eq!(Op::Backspace.apply(9), 0);
        assert_eq!(Op::Backspace.apply(26), 2);
        assert_eq!(Op::Backspace.apply(0), 0);
    }

    #[test]
    fn test_solve_part1() {
        let day = Day {};
        assert_eq!(Op::Octal.apply(123), 173);
        assert_eq!(
            day.parse_and_solve_part1(format!("{}_test1", ID).as_str())
                .unwrap(),
            4268
        );
    }

    #[test]
    fn test_solve_part2() {
        let day = Day {};
        assert_eq!(
            day.parse_and_solve_part2(format!("{}_test1", ID).as_str())
                .unwrap(),
            35332647
        );
    }
}
