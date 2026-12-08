use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::aoc_test;
use rayon::prelude::*;

#[aoc_generator(day4)]
fn parse_input(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|l| l.chars().map(|c| match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                '?' => 0xFF,
                _ => panic!("Unexpected character")
            }).collect())
        .collect()
}

#[aoc(day4, part1)]
fn part1(input: &[Vec<u8>]) -> usize {
    input.par_iter()
        .map(|code| (1..code.len())
            .into_iter()
            .find(|pattern_length| try_find_pattern(code, *pattern_length))
            .unwrap_or(code.len())
        )
        .sum()
}

#[aoc(day4, part2)]
fn part2(input: &[Vec<u8>]) -> usize {
    let code = input.iter().fold(Vec::new(), |mut acc, code| {
        acc.extend(code);
        acc
    });

    (1..code.len()).into_par_iter()
        .by_exponential_blocks()
        .find_first(|pattern_length| try_find_pattern(&code, *pattern_length))
        .unwrap_or(code.len())
}

fn try_find_pattern(code: &Vec<u8>, pattern_length: usize) -> bool {
    let mut chunks = code.chunks(pattern_length);
    let mut pattern = chunks.next().unwrap().to_vec();

    chunks.all(|chunk| {
        // see if the pattern matches, and if we find an unoccupied ? slot in the pattern, fill it if we can
        chunk.iter().enumerate().all(|(i, color)| {
            match (pattern[i], *color) {
                (0xFF, 0xFF) => true, // both ?
                (_, 0xFF) => true, // pattern has a color, chunk has ?
                (0xFF, col) => {
                    // set color in the pattern
                    pattern[i] = col;
                    true
                },
                (pat, col) => pat == col,
            }
        })
    })
}

aoc_test!(test_day4, "../input/2026/day4.txt", 7893, 1995);