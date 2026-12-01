mod util;

use std::{collections::HashMap, error::Error, io::BufRead};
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
        let mut counts = HashMap::with_capacity(input.len());
        for &i in input {
            *counts.entry(i).or_insert(0) += 1;
        }
        let mut sorted = counts.iter().collect::<Vec<_>>();
        sorted.sort_by_key(|e| std::cmp::Reverse(e.1));

        Ok(sorted.iter().map(|i| *i.0).take(3).product())
    }

    fn part2(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        let mut counts = HashMap::with_capacity(input.len());
        for &i in input {
            *counts.entry(i).or_insert(0) += 1;
        }
        let mut sorted = counts.iter().collect::<Vec<_>>();
        sorted.sort_by_key(|e| e.1);

        Ok(sorted.iter().map(|i| *i.0).take(3).product())
    }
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
