use aoc_runner_derive::{aoc, aoc_generator};
use aoclib::aoc_test;

#[aoc_generator(day1)]
fn parse_input(input: &str) -> Vec<u16> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

#[aoc(day1, part1)]
fn part1(input: &[u16]) -> u32 {
    get_product_of_top3(input, u16::MIN, |a, b| a < b)
}

#[aoc(day1, part2)]
fn part2(input: &[u16]) -> u32 {
    get_product_of_top3(input, u16::MAX, |a, b| a > b)
}

fn get_product_of_top3<F>(numbers: &[u16], initial_count: u16, cmp_fn: F) -> u32
where
    F: Fn(&u16, &u16) -> bool
{
    let mut counts: [u16; 1000] = [0; 1000];

    // count the numbers
    for n in numbers {
        counts[*n as usize] += 1;
    }

    let mut slots: [(u16, u16); 3] = [(0, initial_count); 3];
    for (number, count) in counts.iter().enumerate() {
        if *count == 0 { continue; };
        // we keep a list of the highest (or lowest, depending in cmp_fn) counts we have found with the highest count in
        // slot 2 and the third-highest in slot 0.

        // We want to find the highest slot that is lower than the value we have, so:
        // 1. the value we have is higher than the current top value, push 1->0 and 2->1
        // 2. the value we have fits in slot 1, push 1->0
        // 3. the value we have fits in slot 2, nothing to push

        // So, iterate from slot 2 down to 0 and find the first slot that is lower than we have
        for i in (0..3).rev() {
            if cmp_fn(&slots[i].1, count) {
                // we have a higher count, and we want replace this one
                // but first, we need to push back, starting with slot 1 up until slot i that we will take
                for j in 1..=i {
                    slots[j-1] = slots[j];
                }

                slots[i] = (number as u16, *count);
                break;
            }
        }
    }

    slots.into_iter().map(|(n, _)| n as u32).product()
}

aoc_test!(test_day1, "../input/2026/day1.txt", 36376469, 284762202);