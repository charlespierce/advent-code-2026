use aoc_runner_derive::aoc;

use std::collections::HashSet;

#[aoc(day5, part1)]
fn solve_part1(input: &str) -> usize {
    let microwave = Microwave::from(input);
    let mut nums = HashSet::from([0]);

    let next = microwave.possible_nums(&nums);
    nums.extend(next.iter().copied());
    let next = microwave.possible_nums(&next);
    nums.extend(next.iter().copied());
    let next = microwave.possible_nums(&next);
    nums.extend(next.iter().copied());

    nums.into_iter().sum()
}

#[aoc(day5, part2)]
fn solve_part2(input: &str) -> usize {
    let microwave = Microwave::from(input);
    let mut nums = HashSet::new();
    let mut cur = HashSet::from([0]);

    loop {
        let next = microwave.possible_nums(&cur);

        if next == cur {
            break;
        }

        nums.extend(next.iter().copied());
        cur = next;
    }

    nums.into_iter().sum()
}

struct Microwave {
    buttons: Vec<Button>,
}

impl Microwave {
    fn possible_nums(&self, start: &HashSet<usize>) -> HashSet<usize> {
        self.buttons
            .iter()
            .copied()
            .flat_map(|button| start.iter().copied().map(move |value| button.apply(value)))
            .collect()
    }
}

impl From<&str> for Microwave {
    fn from(value: &str) -> Self {
        Microwave {
            buttons: value.trim().split(' ').map(Button::from).collect(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn apply(self, display: usize) -> usize {
        use Button::*;

        let provisional = match self {
            Append(digit) => display * 10 + digit,
            Multiply(factor) => display * factor,
            Divide(divisor) => display / divisor,
            Backspace => display / 10,
            Octal => {
                let string = format!("{display:o}");
                usize::from_str_radix(string.as_ref(), 10).unwrap()
            }
            Replace(from, to) => {
                if display == 0 && from == 0 {
                    return to;
                }

                let mut digits = Vec::new();
                let mut cur = display;

                while cur > 0 {
                    let digit = cur % 10;

                    if digit == from {
                        digits.push(to);
                    } else {
                        digits.push(digit);
                    }

                    cur /= 10;
                }

                digits
                    .into_iter()
                    .rev()
                    .fold(0, |acc, digit| acc * 10 + digit)
            }
        };

        if provisional > 9999 {
            display
        } else {
            provisional
        }
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        use Button::*;

        if value == "[oct]" {
            Octal
        } else if value == "[bksp]" {
            Backspace
        } else if value.starts_with("[*") {
            let factor = usize::from_str_radix(&value[2..(value.len() - 1)], 10).unwrap();

            Multiply(factor)
        } else if value.starts_with("[/") {
            let divisor = usize::from_str_radix(&value[2..(value.len() - 1)], 10).unwrap();

            Divide(divisor)
        } else if value.contains("->") {
            let from = usize::from_str_radix(&value[1..2], 10).unwrap();
            let to = usize::from_str_radix(&value[4..5], 10).unwrap();

            Replace(from, to)
        } else {
            let digit = usize::from_str_radix(&value[1..2], 10).unwrap();

            Append(digit)
        }
    }
}
