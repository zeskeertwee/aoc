use std::cmp::min;
use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::{aoc_test, grid::Grid, vec2::Vector2};
use rayon::prelude::*;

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

#[aoc(day3, part2)]
fn part2(grid: &Grid<bool>) -> usize {
    grid.rows()
        .enumerate()
        .par_bridge()
        .map(|(y, row)| {
            let x1: Vec<usize> = row.iter()
                .enumerate()
                .filter(|(_, v)| **v)
                .map(|(x1, _)| x1)
                .collect();

            let mut count = 0;

            // find all possible rotations of a square with this as an edge
            for x in x1 {
                // we assume that the point's y position is somewhere on the edge between the two 'virtual corners' of the rotated square
                // this 'virtual' square is the square if it were rotated back to it's position with shift = 0
                // we try out all the possible shift values that are possible for the current position
                for shift in 0..=x {
                    // find the virtual top left corner of the square
                    let virtual_corner = Vector2::new(x - shift, y);
                    // try all possible square sizes for this virtual edge that fit within the grid
                    for square_size in (shift + 1)..min(grid.width - virtual_corner.x, grid.height - virtual_corner.y) {
                        let bottom_y = y + square_size;
                        let left_x = virtual_corner.x;
                        let right_x = left_x + square_size;

                        // probe all the points to see if they contain a tree
                        if grid[&Vector2::new(right_x, y + shift)]
                            && grid[&Vector2::new(right_x - shift, bottom_y)]
                            && grid[&Vector2::new(left_x, bottom_y - shift)]
                        {
                            count += 1;
                        }
                    }
                }
            }

            count
        }).sum()
}

aoc_test!(test_day3, "../input/2026/day3.txt", 312, 1417);