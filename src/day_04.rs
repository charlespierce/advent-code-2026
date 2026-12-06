use aoc_runner_derive::aoc;

#[aoc(day4, part1)]
fn solve_part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| Barcode::from(line).minimum_instructions())
        .sum()
}

#[aoc(day4, part2)]
fn solve_part2(input: &str) -> usize {
    Barcode::from(input.replace('\n', "").as_ref()).minimum_instructions()
}

struct Barcode {
    colors: Vec<Color>,
}

impl Barcode {
    fn minimum_instructions(&self) -> usize {
        for len in 1..self.colors.len() {
            let pattern = Pattern::from(&self.colors[0..len]);

            if self.check(pattern) {
                return len;
            }
        }

        self.colors.len()
    }

    fn check(&self, mut pattern: Pattern) -> bool {
        let pattern_len = pattern.len();
        for i in pattern_len..self.colors.len() {
            if !pattern.match_next(self.colors[i]) {
                return false;
            }
        }

        true
    }
}

impl From<&str> for Barcode {
    fn from(value: &str) -> Self {
        Barcode {
            colors: value.chars().map(Color::from).collect(),
        }
    }
}

struct Pattern {
    colors: Vec<Color>,
    cur_index: usize,
}

impl Pattern {
    fn match_next(&mut self, other: Color) -> bool {
        let cur = self.colors[self.cur_index];

        let result = match cur.try_match(other) {
            Match::Yes => true,
            Match::No => false,
            Match::SetValue(value) => {
                self.colors[self.cur_index] = value;
                true
            }
        };

        self.cur_index = (self.cur_index + 1) % self.colors.len();

        result
    }

    fn len(&self) -> usize {
        self.colors.len()
    }
}

impl<'a> From<&'a [Color]> for Pattern {
    fn from(value: &'a [Color]) -> Self {
        Self {
            colors: Vec::from(value),
            cur_index: 0,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Indeterminate,
}

#[derive(Debug, Clone, Copy)]
enum Match {
    Yes,
    No,
    SetValue(Color),
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        use Color::*;

        match value {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            '?' => Indeterminate,
            _ => panic!("Invalid Color"),
        }
    }
}

impl Color {
    fn try_match(self, other: Color) -> Match {
        if other == Color::Indeterminate || self == other {
            Match::Yes
        } else if self == Color::Indeterminate {
            Match::SetValue(other)
        } else {
            Match::No
        }
    }
}
