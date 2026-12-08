use aoc_runner_derive::aoc;

#[aoc(day8, part1)]
fn solve_part1(input: &str) -> String {
    let (generator, start, length) = parse_input(input);

    generator.generate(start, length)
}

#[aoc(day8, part2)]
fn solve_part2(input: &str) -> String {
    let (generator, start, length) = parse_input(input);

    let start = start + 100_000_000_000_000;

    generator.generate(start, length)
}

struct PasswordGenerator {
    seed: String,
}

impl PasswordGenerator {
    fn generate(&self, start: usize, length: usize) -> String {
        let mut value = String::with_capacity(length);

        for i in start..(start + length) {
            value.push(self.determine_nth_character(i));
        }

        value
    }

    fn determine_nth_character(&self, n: usize) -> char {
        let mut cur = n;
        let seed_length = self.seed.len();

        while cur > seed_length {
            let (step, offset) = determine_step_number_offset(cur - seed_length);

            cur = step + offset
        }

        self.seed.chars().nth(cur - 1).unwrap()
    }
}

impl From<&str> for PasswordGenerator {
    fn from(value: &str) -> Self {
        let seed = value.strip_prefix("Seed: ").unwrap().to_owned();

        Self { seed }
    }
}

fn parse_input(input: &str) -> (PasswordGenerator, usize, usize) {
    let mut lines = input.trim().lines();

    let generator = PasswordGenerator::from(lines.next().unwrap());
    let start = parse_password_start(lines.next().unwrap());
    let length = parse_password_length(lines.next().unwrap());

    (generator, start, length)
}

fn parse_password_start(input: &str) -> usize {
    input
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap()
}

fn parse_password_length(input: &str) -> usize {
    input
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap()
}

fn determine_step_number_offset(char_no: usize) -> (usize, usize) {
    let inside_root = 8 * char_no + 1;
    let step_raw = ((inside_root as f64).sqrt() - 1.0) / 2.0;
    let step = step_raw.ceil() as usize;

    let step_full = (step * (step + 1)) / 2;
    let offset = step_full - char_no;

    (step, offset)
}
