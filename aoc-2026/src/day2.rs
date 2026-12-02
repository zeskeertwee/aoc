use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::aoc_test;

#[aoc_generator(day2)]
fn parse_input(input: &str) -> Vec<i8> {
    let mut parsed = vec![0];

    parsed.extend(input.chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected character")
    }));

    parsed
}

#[aoc(day2, part1)]
fn part1(input: &[i8]) -> u16 {
    input.windows(2)
        .map(|n| {
            (if n[1] <= n[0] {
                // we have to wrap
                6
            } else {
                0
            }) + (n[1] - n[0])
        }).map(|v| v as u16).sum()
}

#[aoc(day2, part2)]
fn part2(input: &[i8]) -> u16 {
    let mut counts: [u16; 6] = [0; 6];

    for i in input {
        counts[*i as usize] += 1;
    }

    // for each repetition of a color, we add 6 to the total
    // between each color, we have a max. distance of 5 (assuming we have all colors > 0)
    let mut total = 0;
    for i in 0..6 {
        if counts[i] != 0 {
            // we need the distance between this color and the next that has a count of > 0
            for j in (i+1)..6 {
                if counts[j] != 0 {
                    total += (6 - (j - i)) as u16;
                    counts[i] -= 1;
                    break;
                }
            }
        }
    }

    for i in (0..6).rev() {
        // remove 1 from the last color, as we stop there
        if counts[i] != 0 {
            counts[i] -= 1;
            break;
        }
    }

    total += counts.into_iter().sum::<u16>() * 6;
    total
}

aoc_test!(test_day2, "../input/2026/day2.txt", 3672, 5959);