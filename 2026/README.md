# Advent of Code 2026

https://adventofcode.com/2026/

Solutions will be done in Rust.

## Running

```bash
cargo run --release --bin day01
```

## Testing

```bash
cargo test --bin day01
```

## Benchmarking

Every day binary accepts `--bench [iterations]` (default 100000). It runs parsing,
part 1 and part 2 that many times and prints the average times plus a README
performance table line:

```bash
cargo run --release --bin day01 -- --bench 100000
```

Results must be stable across iterations; iterations producing a different
result are skipped with a warning.

## ENV Variables

`INPUT` can be set to provide a path to a specific file as input. Otherwise, `inputs/day{ID}.txt` will be used.

## Personal Times

Times are normalized from input download to correct answer, not the release time on the website.

|  Day |   Part 1 |   Part 2 |                     Notes |
| ---: | -------: | -------: | ------------------------: |
|   01 | 00:01:48 | 00:03:10 |                           |
|   02 | 00:25:08 | 00:43:19 |                           |
|   03 | 00:38:16 | 01:43:22 | Input correct, test fails |
|   04 |          |          |                           |
|   05 |          |          |                           |
|   06 |          |          |                           |
|   07 |          |          |                           |
|   08 |          |          |                           |
|   09 |          |          |                           |
|   10 |          |          |                           |
|   11 |          |          |                           |
|   12 |          |          |                           |

## Performance

Please note that the following numbers are relative, and should only be used to compare the performance between commits and days.

|  Day | Parsing |  Part 1 |    Part 2 |             Notes |
| ---: | ------: | ------: | --------: | ----------------: |
|   01 | 61.30µs | 21.92µs |   21.45µs |                   |
|   01 | 60.13µs | 25.83µs |   25.78µs | Itertools version |
|   02 |  5.58µs |  0.75µs |  416.80µs |                   |
|   03 | 61.41µs | 76.42µs | 5314.73µs |                   |  |
|   04 |         |         |           |                   |
|   05 |         |         |           |                   |
|   06 |         |         |           |                   |
|   07 |         |         |           |                   |
|   08 |         |         |           |                   |
|   09 |         |         |           |                   |
|   10 |         |         |           |                   |
|   11 |         |         |           |                   |
|   12 |         |         |           |                   |
