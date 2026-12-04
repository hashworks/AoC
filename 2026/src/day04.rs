mod util;

use std::{error::Error, io::BufRead};
use util::{aoc::AoCDay, input::get_reader};

const ID: &str = "day04";
type Input = Vec<Vec<Color>>;
type Output = usize;

#[derive(Debug, Copy, Clone, PartialEq)]
enum Color {
    Unknown = 0,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

struct Day {}

impl AoCDay<Input, Output> for Day {
    fn parse_input(&self, id: &str) -> Result<Input, Box<dyn Error>> {
        get_reader(id)?
            .lines()
            .map(|l| {
                Ok(l?
                    .chars()
                    .map(|c| match c {
                        'r' => Color::Red,
                        'o' => Color::Orange,
                        'y' => Color::Yellow,
                        'g' => Color::Green,
                        'b' => Color::Blue,
                        'v' => Color::Violet,
                        _ => Color::Unknown,
                    })
                    .collect())
            })
            .collect()
    }

    fn part1(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        Ok(input.iter().map(min_instructions).sum())
    }

    fn part2(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        Ok(min_instructions(&input.concat()))
    }
}

fn min_instructions(colors: &Vec<Color>) -> usize {
    let distinct = distinct(colors);

    if distinct <= 1 {
        1
    } else {
        'min_in: for min_in in distinct as usize..colors.len() {
            let mut ins = colors[..min_in].to_vec();

            for i in (min_in..=colors.len()).step_by(min_in) {
                let window = &colors[i..(i + min_in).min(colors.len())];

                for (pos, &color) in window.iter().enumerate() {
                    if color != Color::Unknown {
                        if ins[pos] == Color::Unknown {
                            ins[pos] = color;
                        } else if ins[pos] != color {
                            continue 'min_in;
                        }
                    }
                }
            }

            return min_in;
        }

        colors.len()
    }
}

fn distinct(v: &[Color]) -> u32 {
    let mut mask = 0u8;
    for &c in v {
        match c {
            Color::Unknown => {}
            c => mask |= 1 << (c as u8),
        }
    }
    mask.count_ones()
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
    }

    #[test]
    fn test_solve_part2() {
        let day = Day {};
        assert_eq!(
            day.parse_and_solve_part2(format!("{}_test2", ID).as_str())
                .unwrap(),
            16
        );
    }
}
