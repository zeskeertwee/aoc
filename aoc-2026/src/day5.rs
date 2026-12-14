use std::cmp::Ordering;
use std::collections::BinaryHeap;
use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::aoc_test;
use rustc_hash::FxHashSet;

#[derive(Copy, Clone, Debug)]
enum MicrowaveButton {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace {
        a: u8,
        b: u8,
    },
    Octal,
    Backspace
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Microwave {
    num: u32
}

#[derive(PartialEq, Eq, Debug)]
struct QueueElement {
    microwave: Microwave,
    depth: u8
}

impl Microwave {
    fn new() -> Self {
        Self { num: 0 }
    }

    fn apply_button(&self, button: MicrowaveButton) -> Self {
        Self { num: match button {
            MicrowaveButton::Append(a) => (self.num * 10) + a as u32,
            MicrowaveButton::Multiply(n) => self.num * n as u32,
            MicrowaveButton::Divide(n) => self.num / n as u32,
            MicrowaveButton::Replace { a, b } => {
                if self.num == 0 {
                    if a == 0 { b as u32 } else { 0 }
                } else {
                    // extract the number digits
                    let n_digits = self.num.ilog10() + 1;
                    let mut digits: Vec<u8> = (0..n_digits).into_iter()
                        .map(|power| ((self.num % 10u32.pow(power + 1)) / 10u32.pow(power)) as u8)
                        .collect();

                    // replace the digits
                    for digit in digits.iter_mut() {
                        if *digit == a {
                            *digit = b;
                        }
                    }

                    // combine digits into a number again
                    digits_to_num(digits)
                }
            },
            MicrowaveButton::Octal => {
                let mut octal_digits = Vec::with_capacity(10);
                let mut quotient = self.num;
                while quotient != 0 {
                    octal_digits.push((quotient & 0b111) as u8);
                    quotient >>= 3;
                }

                digits_to_num(octal_digits)
            },
            MicrowaveButton::Backspace => self.num / 10
        }}
    }
}

impl PartialOrd for QueueElement {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        other.depth.partial_cmp(&self.depth)
    }
}

impl Ord for QueueElement {
    fn cmp(&self, other: &Self) -> Ordering {
        other.depth.cmp(&self.depth)
    }
}

#[aoc_generator(day5)]
fn parse_input(input: &str) -> Vec<MicrowaveButton> {
    input.split_whitespace()
        .map(|text| {
            // account for the [ and ]
            let inst_length = text.len() - 2;
            let chars: Vec<char> = text.chars().collect();

            match inst_length {
                1 => MicrowaveButton::Append(chars[1] as u8 - '0' as u8),
                2 => match chars[1] {
                    '/' => MicrowaveButton::Divide(chars[2] as u8 - '0' as u8),
                    '*' => MicrowaveButton::Multiply(chars[2] as u8 - '0' as u8),
                    _ => unreachable!()
                },
                3 => MicrowaveButton::Octal,
                4 => match chars[2] {
                    '-' => MicrowaveButton::Replace {
                        a: chars[1] as u8 - '0' as u8,
                        b: chars[4] as u8 - '0' as u8
                    },
                    'k' => MicrowaveButton::Backspace,
                    _ => unreachable!()
                },
                _ => unreachable!()
            }
        })
        .collect()
}

#[aoc(day5, part1)]
fn part1(input: &[MicrowaveButton]) -> usize {
    bfs_explore_all_states(input, 3)
}

#[aoc(day5, part2)]
fn part2(input: &[MicrowaveButton]) -> usize {
    bfs_explore_all_states(input, 255)
}

fn bfs_explore_all_states(buttons: &[MicrowaveButton], max_depth: u8) -> usize {
    let mut queue: BinaryHeap<QueueElement> = BinaryHeap::with_capacity(200);
    let mut seen_numbers: FxHashSet<u32> = FxHashSet::default();

    queue.push(QueueElement {
        microwave: Microwave::new(),
        depth: 0
    });

    while let Some(element) = queue.pop() {
        seen_numbers.insert(element.microwave.num);

        if element.depth == max_depth {
            continue;
        }

        for button in buttons {
            let new_m = element.microwave.apply_button(*button);

            if element.microwave.num == new_m.num || new_m.num > 9999 || seen_numbers.contains(&new_m.num) {
                continue;
            }

            queue.push(QueueElement {
                microwave: element.microwave.apply_button(*button),
                depth: element.depth + 1
            });
        }
    }

    seen_numbers.into_iter().map(|n| n as usize).sum()
}

fn digits_to_num(digits: Vec<u8>) -> u32 {
    digits.into_iter()
        .enumerate()
        .map(|(i, digit)| (digit as u32) * 10u32.pow(i as u32))
        .sum()
}

aoc_test!(test_day5, "../input/2026/day5.txt", 20946, 38466243);
