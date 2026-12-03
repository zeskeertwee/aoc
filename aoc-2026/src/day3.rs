use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::{aoc_test, grid::Grid, vec2::Vector2};

#[aoc_generator(day3)]
fn parse_input(input: &str) -> Grid<bool> {
    Grid::parse(input, |c| c == '#')
}

#[aoc(day3, part1)]
fn part1(grid: &Grid<bool>) -> usize {
    // Enumerate all rows, and find all edges of a potential rectangle
    grid.rows()
        .enumerate()
        .map(|(y1, row)| {
            // Find edges as pairs of x1 x2 where both positions have a tree
            let x: Vec<usize> = row.iter()
                .enumerate()
                .filter(|(_, v)| **v)
                .map(|(x1, _)| x1)
                .collect();

            if x.len() < 2 {
                return 0;
            }

            let mut count = 0;

            for i in 0..(x.len() - 1) {
                'inner: for j in (i + 1)..x.len() {
                    // we know the required y for this to be a square
                    let required_y = y1 + (x[j] - x[i]);
                    if required_y >= grid.height {
                        break 'inner;
                    }
                    if grid[&Vector2::new(x[j], required_y)] && grid[&Vector2::new(x[i], required_y)] {
                        count += 1;
                    }
                }
            }

            count
        }).sum()
}

aoc_test!(test_day3, "../input/2026/day3.txt", 312);