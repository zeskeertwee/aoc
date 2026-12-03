use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::{aoc_test, grid::Grid, vec2::Vector2};
use fxhash::{FxHashMap, FxHashSet};

#[aoc_generator(day3)]
fn parse_input(input: &str) -> Grid<bool> {
    Grid::parse(input, |c| c == '#')
}

#[aoc(day3, part1)]
fn part1(grid: &Grid<bool>) -> usize {
    // stores (y1, x1, x2)
    let mut edgemap: FxHashSet<(u8, u8, u8)> = FxHashSet::default();

    // Enumerate all rows, and find all edges of a potential rectangle
    grid.rows()
        .enumerate()
        .map(|(y1, row)| {
            // Find edges as pairs of x1 x2 where both positions have a tree
            let x: Vec<u8> = row.iter()
                .enumerate()
                .filter(|(_, v)| **v)
                .map(|(x1, _)| x1 as u8)
                .collect();

            if x.len() < 2 {
                return 0;
            }

            let mut count = 0;

            for i in 0..(x.len() - 1) {
                for j in (i + 1)..x.len() {
                    // we know the required y for this to be a square
                    let required_y = y1 as u8 - (x[j] - x[i]);
                    if edgemap.contains(&(required_y, x[i], x[j])) {
                        count += 1;
                    }

                    edgemap.insert((y1 as u8, x[i], x[j]));
                }
            }

            count
        }).sum()
}

aoc_test!(test_day3, "../input/2026/day3.txt", 312);