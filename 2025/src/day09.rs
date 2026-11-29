mod util;

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
use std::{collections::BTreeMap, error::Error, io::BufRead};
use util::{aoc::AoCDay, input::get_reader};

const ID: &str = "day09";
type Input = Vec<(isize, isize)>;
type Output = isize;

struct Day {}

impl AoCDay<Input, Output> for Day {
    fn parse_input(&self, id: &str) -> Result<Input, Box<dyn Error>> {
        get_reader(id)?
            .lines()
            .map(|l| {
                let l = l?;
                let (x, y) = l.split_once(',').ok_or("Invalid input: failed to split")?;
                let x = x.parse()?;
                let y = y.parse()?;
                Ok((x, y))
            })
            .collect()
    }

    fn part1(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        input
            .iter()
            .enumerate()
            .map(|(i, (x1, y1))| {
                input
                    .iter()
                    .skip(i)
                    .map(|(x2, y2)| ((x2 - x1).abs() + 1) * ((y2 - y1).abs() + 1))
                    .max()
                    .unwrap_or(0)
            })
            .max()
            .ok_or("No max found".into())
    }

    fn part2(&self, input: &Input) -> Result<Output, Box<dyn Error>> {
        let mut max_x = 0;
        let mut max_y = 0;

        // Note: A vec rarely contains more than one element.
        // For my input this happened only once
        let mut x_edges: BTreeMap<_, Vec<_>> = BTreeMap::new(); // north to south
        let mut y_edges: BTreeMap<_, Vec<_>> = BTreeMap::new(); // west to east

        // The list wraps, so the first red tile is also connected to the last red tile
        let mut pairs = input.windows(2).collect::<Vec<_>>();
        let first_input = input.first().ok_or("Empty input")?;
        let last_input = input.last().ok_or("Empty input")?;
        let wrap_pair = [*last_input, *first_input];
        pairs.push(&wrap_pair);

        for pair in pairs {
            let x1 = pair[0].0;
            let y1 = pair[0].1;
            let x2 = pair[1].0;
            let y2 = pair[1].1;

            max_x = max_x.max(x1);
            max_x = max_x.max(x2);
            max_y = max_y.max(y1);
            max_y = max_y.max(y2);

            if x1 == x2 {
                let y_range = y1.min(y2)..=y1.max(y2);
                if let Some(existing_list) = x_edges.get_mut(&y1) {
                    existing_list.push(y_range);
                } else {
                    x_edges.insert(x1, vec![y_range]);
                }
            } else if y1 == y2 {
                let x_range = x1.min(x2)..=x1.max(x2);
                if let Some(existing_list) = y_edges.get_mut(&y1) {
                    existing_list.push(x_range);
                } else {
                    y_edges.insert(y1, vec![x_range]);
                }
            }
        }

        max_y += 1;
        max_x += 1;

        let mut rectangles = input
            .iter()
            .enumerate()
            .flat_map(|(i, (x1, y1))| {
                input
                    .par_iter()
                    .skip(i)
                    .map(|(x2, y2)| {
                        let size = ((x2 - x1).abs() + 1) * ((y2 - y1).abs() + 1);
                        ((x1, y1), (x2, y2), size)
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        rectangles.sort_by(|(_, _, size_a), (_, _, size_b)| size_b.cmp(size_a));

        rectangles
            .iter()
            .find(|(c1, c2, _)| {
                let x1 = (*c1.0).abs();
                let y1 = (*c1.1).abs();
                let x2 = (*c2.0).abs();
                let y2 = (*c2.1).abs();

                let c3 = (&x1, &y2);
                let c4 = (&x2, &y1);

                for &(&x, &y) in [c1, c2, &c3, &c4] {
                    let nothernmost_point = if x1 == x && y1 < y {
                        y1
                    } else if x2 == x && y2 < y {
                        y2
                    } else {
                        0
                    };
                    if y_edges
                        .range(nothernmost_point..=y)
                        .filter(|(_, x_ranges)| x_ranges.iter().any(|x_range| x_range.contains(&x)))
                        .count()
                        & 1
                        == 0
                    {
                        return false;
                    }

                    let southernmost_point = if x1 == x && y1 > y {
                        y1
                    } else if x2 == x && y2 > y {
                        y2
                    } else {
                        max_y
                    };
                    if y_edges
                        .range(y..=southernmost_point)
                        .filter(|(_, x_ranges)| x_ranges.iter().any(|x_range| x_range.contains(&x)))
                        .count()
                        & 1
                        == 0
                    {
                        return false;
                    }

                    let easternmost = if y1 == y && x1 < x {
                        x1
                    } else if y2 == y && x2 < x {
                        x2
                    } else {
                        0
                    };
                    if x_edges
                        .range(easternmost..=x)
                        .filter(|(_, y_ranges)| y_ranges.iter().any(|y_range| y_range.contains(&y)))
                        .count()
                        & 1
                        == 0
                    {
                        return false;
                    }

                    let westernmost_point = if y1 == y && x1 > x {
                        x1
                    } else if y2 == y && x2 > x {
                        x2
                    } else {
                        max_x
                    };
                    if x_edges
                        .range(x..=westernmost_point)
                        .filter(|(_, y_ranges)| y_ranges.iter().any(|y_range| y_range.contains(&y)))
                        .count()
                        & 1
                        == 0
                    {
                        return false;
                    }
                }

                true
            })
            .ok_or("No valid rectangle found".into())
            .map(|(_, _, size)| size)
            .copied()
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
            50
        );
    }

    #[test]
    fn test_solve_part2() {
        let day = Day {};
        assert_eq!(
            day.parse_and_solve_part2(format!("{}_test1", ID).as_str())
                .unwrap(),
            24
        );
    }
}
