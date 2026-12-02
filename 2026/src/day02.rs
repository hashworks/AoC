mod util;

use std::{error::Error, io::BufRead, iter::once};
use util::{aoc::AoCDay, input::get_reader};

const ID: &str = "day02";
type Input = Vec<usize>;
type Output = usize;

struct Day {}

fn lookup(a: usize, b: usize) -> usize {
    let d = (b + 6 - a) % 6;
    if d == 0 { 6 } else { d }
}

impl AoCDay<Input, Output> for Day {
    fn parse_input(&self, id: &str) -> Result<Input, Box<dyn Error>> {
        Ok(once('r')
            .chain(
                get_reader(id)?
                    .lines()
                    .next()
                    .ok_or("Parse Error")??
                    .chars(),
            )
            .map(|c| {
                match c {
                    'r' => Some(0),
                    'o' => Some(1),
                    'y' => Some(2),
                    'g' => Some(3),
                    'b' => Some(4),
                    'v' => Some(5),
                    _ => None,
                }
                .ok_or("Parse Error")
            })
            .collect::<Result<Vec<usize>, _>>()?)
    }

    fn part1(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        Ok(input.windows(2).map(|pair| lookup(pair[0], pair[1])).sum())
    }

    fn part2(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        let mut input = input.clone();

        for i in 0..input.len() - 1 {
            let l = input[i];
            let max_j = input[i + 1..]
                .iter()
                .enumerate()
                .rev()
                .max_by_key(|(_, c)| lookup(l, **c))
                .map(|(k, _)| i + 1 + k)
                .unwrap();
            input.swap(i + 1, max_j);
        }

        Ok(input.windows(2).map(|pair| lookup(pair[0], pair[1])).sum())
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
            16
        );
        assert_eq!(
            day.parse_and_solve_part1(format!("{}_test2", ID).as_str())
                .unwrap(),
            11
        );
        assert_eq!(
            day.parse_and_solve_part1(format!("{}_test3", ID).as_str())
                .unwrap(),
            30
        );
        assert_eq!(
            day.parse_and_solve_part1(format!("{}_test4", ID).as_str())
                .unwrap(),
            35
        );
    }

    #[test]
    fn test_solve_part2() {
        let day = Day {};
        assert_eq!(
            day.parse_and_solve_part2(format!("{}_test5", ID).as_str())
                .unwrap(),
            32
        );
        assert_eq!(
            day.parse_and_solve_part2(format!("{}_test6", ID).as_str())
                .unwrap(),
            33
        );
        assert_eq!(
            day.parse_and_solve_part2(format!("{}_test7", ID).as_str())
                .unwrap(),
            55
        );
        assert_eq!(
            day.parse_and_solve_part2(format!("{}_test8", ID).as_str())
                .unwrap(),
            103
        );
    }
}
