mod util;

use itertools::Itertools;
use std::{cmp::Reverse, collections::HashMap, error::Error, io::BufRead};
use util::{aoc::AoCDay, input::get_reader};

const ID: &str = "day01";
type Input = Vec<usize>;
type Output = usize;

struct Day {}

impl AoCDay<Input, Output> for Day {
    fn parse_input(&self, id: &str) -> Result<Input, Box<dyn Error>> {
        get_reader(id)?.lines().map(|l| Ok(l?.parse()?)).collect()
    }

    fn part1(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        Ok(counts(input)
            .into_iter()
            .sorted_by_key(|&(_, c)| Reverse(c))
            .take(3)
            .map(|(id, _)| id)
            .product())
    }

    fn part2(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        Ok(counts(input)
            .into_iter()
            .sorted_by_key(|&(_, c)| c)
            .take(3)
            .map(|(id, _)| id)
            .product())
    }
}

fn counts(input: &Input) -> HashMap<usize, usize> {
    input
        .iter()
        .fold(HashMap::with_capacity(input.len()), |mut m, &i| {
            *m.entry(i).or_insert(0) += 1;
            m
        })
}

fn main() {
    Day {}.run(ID);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part1() {
        let day = Day {};
        assert_eq!(
            day.parse_and_solve_part1(format!("{}_test1", ID).as_str())
                .unwrap(),
            186276
        );
    }

    #[test]
    fn test_solve_part2() {
        let day = Day {};
        assert_eq!(
            day.parse_and_solve_part2(format!("{}_test1", ID).as_str())
                .unwrap(),
            193050
        );
    }
}
