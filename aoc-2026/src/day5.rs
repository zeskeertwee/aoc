use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::aoc_test;
use fxhash::FxHashSet;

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

#[derive(Clone, Debug)]
struct Microwave {
    num: u16,
    log: Vec<MicrowaveButton>
}

impl Microwave {
    fn new() -> Self {
        Self { num: 0, log: vec![] }
    }

    fn apply_button(&self, button: MicrowaveButton) -> Self {
        let mut log = self.log.clone();
        log.push(button);

        Self { log, num: match button {
            MicrowaveButton::Append(n) => (self.num * 10) + n as u16,
            MicrowaveButton::Multiply(n) => self.num * n as u16,
            MicrowaveButton::Divide(n) => self.num / n as u16,
            MicrowaveButton::Replace { a, b } => {
                if self.num == 0 {
                    if a == 0 { b as u16 } else { 0 }
                } else {
                    // extract the number digits
                    let n_digits = self.num.ilog10() + 1;
                    let mut digits: Vec<u8> = (0..n_digits).into_iter()
                        .map(|power| ((self.num % 10u16.pow(power + 1)) / 10u16.pow(power)) as u8)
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
                let mut num = self.num;
                while num != 0 {
                    let quotient = num / 8;
                    let remainder = num - (quotient * 8);
                    num = quotient;

                    octal_digits.push(remainder as u8);
                }

                digits_to_num(octal_digits)
            },
            MicrowaveButton::Backspace => self.num / 10
        }}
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
    let mut seen_numbers = FxHashSet::default();
    try_all_buttons(Microwave::new(), &mut seen_numbers, input, 0, 3);
    seen_numbers.into_iter().map(|n| n as usize).sum()
}

fn try_all_buttons(m: Microwave, seen_numbers: &mut FxHashSet<u16>, buttons: &[MicrowaveButton], depth: u8, max_depth: u8) {
    if depth == max_depth {
        seen_numbers.insert(m.num);
        return;
    }

    for button in buttons {
        try_all_buttons(m.apply_button(*button), seen_numbers, buttons, depth + 1, max_depth);
    }
}

fn digits_to_num(digits: Vec<u8>) -> u16 {
    digits.into_iter()
        .enumerate()
        .map(|(i, digit)| (digit as u16) * 10u16.pow(i as u32))
        .sum()
}

aoc_test!(test_day5, "../input/2026/day5.txt", 20946);