## Advent of Code 2026
The goal is to solve all AoC 2026 exercises (both parts) in <100ms.

| Day | Part 1  | Part 2  | Libraries      |
|-----|---------|---------|----------------|
| 1   | 2.062μs | 2.188μs |                |
| 2   | 136.1ns | 543.0ns |                |
| 3   | 33.47μs | 321.2μs | Rayon (part 2) |
| 4   | 60.61μs | 294.3μs | Rayon          |
| 5   | 4.685μs | 9.748ms | FxHash         |
| 6   | 171.2μs |         |                |
| 7   |         |         |                |
| 8   |         |         |                |
| 9   |         |         |                |
| 10  |         |         |                |
| 11  |         |         |                |
| 12  |         |         |                |

All benchmarked on `Ryzen 7 3700X, 48GB (2 x 8GB, 2 x 16GB) 3200MT/s` desktop using `cargo aoc bench -d [day]`.
