use std::env;
use std::error::Error;
use std::time::Instant;

const DEFAULT_BENCH_ITERATIONS: usize = 100;

pub(crate) trait AoCDay<I, O: std::fmt::Display> {
    fn parse_input(&self, id: &str) -> Result<I, Box<dyn Error>>;
    fn part1(&self, input: &I) -> Result<O, Box<dyn Error>>;
    fn part2(&self, input: &I) -> Result<O, Box<dyn Error>>;

    fn run(&self, id: &str) {
        let args: Vec<String> = env::args().skip(1).collect();

        if args.first().map(String::as_str) == Some("--bench") {
            let iterations = args
                .get(1)
                .and_then(|a| a.parse::<usize>().ok())
                .unwrap_or(DEFAULT_BENCH_ITERATIONS)
                .max(1);
            self.run_bench(id, iterations);
            return;
        }

        let before_parsing = Instant::now();
        let input = self.parse_input(id).unwrap();

        println!("parsing took {:?}", before_parsing.elapsed());

        let before_part1 = Instant::now();
        let part1 = self.part1(&input);
        println!(
            "{} part1 (took {:?}): {}",
            id,
            before_part1.elapsed(),
            part1.unwrap(),
        );
        let pefore_part2 = Instant::now();
        let part2 = self.part2(&input);
        println!(
            "{} part2 (took {:?}): {}",
            id,
            pefore_part2.elapsed(),
            part2.unwrap(),
        );
    }

    /// Runs parsing, part 1 and part 2 `iterations` times and prints the
    /// average times plus a README performance table line.
    fn run_bench(&self, id: &str, iterations: usize) {
        println!("benchmarking {id} with {iterations} iterations…");

        // Warmup run, not timed: process hot and OS caches warm.
        let warmup = self.parse_input(id).unwrap();
        self.part1(&warmup).unwrap();
        self.part2(&warmup).unwrap();

        let mut parse_ns: u128 = 0;
        let mut part1_ns: u128 = 0;
        let mut part2_ns: u128 = 0;
        let mut measured: usize = 0;
        let mut results = (String::new(), String::new());

        for i in 0..iterations {
            let start = Instant::now();
            let input = self.parse_input(id).unwrap();
            let parse_elapsed = start.elapsed().as_nanos();

            let start = Instant::now();
            let part1 = self.part1(&input).unwrap().to_string();
            let part1_elapsed = start.elapsed().as_nanos();

            let start = Instant::now();
            let part2 = self.part2(&input).unwrap().to_string();
            let part2_elapsed = start.elapsed().as_nanos();

            if measured == 0 {
                results = (part1, part2);
            } else if part1 != results.0 || part2 != results.1 {
                eprintln!("warning: inconsistent result in iteration {i}, skipping it");
                continue;
            }

            parse_ns += parse_elapsed;
            part1_ns += part1_elapsed;
            part2_ns += part2_elapsed;
            measured += 1;
        }

        let day = id.trim_start_matches("day");

        let avg_parse = fmt_us(ns_average(parse_ns, measured));
        let avg_part1 = fmt_us(ns_average(part1_ns, measured));
        let avg_part2 = fmt_us(ns_average(part2_ns, measured));

        println!("parsing  avg {avg_parse}");
        println!("part1    avg {avg_part1} → {}", results.0);
        println!("part2    avg {avg_part2} → {}", results.1);

        println!("\nREADME line:\n| {:>4} | {:>7} | {:>7} | {:>7} |  |", day, avg_parse, avg_part1, avg_part2);
    }

    #[allow(unused)]
    fn parse_and_solve_part1(&self, id: &str) -> Result<O, Box<dyn Error>> {
        let input = self.parse_input(id)?;
        self.part1(&input)
    }

    #[allow(unused)]
    fn parse_and_solve_part2(&self, id: &str) -> Result<O, Box<dyn Error>> {
        let input = self.parse_input(id)?;
        self.part2(&input)
    }
}

fn ns_average(ns: u128, iterations: usize) -> f64 {
    ns as f64 / iterations as f64
}

fn fmt_us(ns: f64) -> String {
    format!("{:.2}µs", ns / 1000.0)
}
