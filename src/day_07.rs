use aoc_runner_derive::aoc;

use crate::gaussian::forward_eliminate;
use indexmap::IndexSet;
use regex::regex;

#[aoc(day7, part1)]
fn solve_part1(input: &str) -> String {
    let system = InstructionSystem::from(input);

    let (x, y) = system.solve_for("SHOVEL");

    format!("{},{}", x.round() as isize, y.round() as isize)
}

#[aoc(day7, part2)]
fn solve_part2(input: &str) -> String {
    let system = InstructionSystem::from(input);

    let (x, y) = system.solve_for("X");

    format!("{},{}", x.round() as isize, y.round() as isize)
}

struct InstructionSystem {
    ids: IndexSet<String>,
    coefficients: Vec<Vec<f64>>,
}

impl InstructionSystem {
    fn solve_for(mut self, id: &str) -> (f64, f64) {
        let cur_index = self.ids.get_index_of(id).unwrap();
        let last_index = self.ids.len() - 1;

        for row in &mut self.coefficients {
            row.swap(cur_index, last_index);
        }

        forward_eliminate(&mut self.coefficients);

        let last_row = self.coefficients.last().unwrap();
        let factor = last_row[last_index];

        if factor < f64::EPSILON {
            panic!("Solve failed");
        }

        let x = last_row[self.ids.len()] / factor;
        let y = last_row[self.ids.len() + 1] / factor;

        (x, y)
    }
}

impl From<&str> for InstructionSystem {
    fn from(value: &str) -> Self {
        let instructions: Vec<_> = value.trim().lines().map(parse_instruction).collect();

        let ids: IndexSet<_> = instructions
            .iter()
            .flat_map(|(id, instruction)| match instruction {
                Instruction::At(_, _) => vec![id.clone()],
                Instruction::Between(first, second) => {
                    vec![id.clone(), first.clone(), second.clone()]
                }
                Instruction::Relative(other, _, _) => vec![id.clone(), other.clone()],
            })
            .collect();

        let vec_size = ids.len();

        let coefficients = instructions
            .into_iter()
            .map(|(id, instruction)| {
                let mut row = vec![0.0; vec_size + 2];
                let id_idx = ids.get_index_of(&id).unwrap();
                row[id_idx] = 1.0;

                match instruction {
                    Instruction::At(x, y) => {
                        row[vec_size] = x as f64;
                        row[vec_size + 1] = y as f64;
                    }
                    Instruction::Relative(other, dx, dy) => {
                        // Ax - Ox = dx, Ay - Oy = dy
                        let other_idx = ids.get_index_of(&other).unwrap();
                        row[other_idx] = -1.0;
                        row[vec_size] = dx as f64;
                        row[vec_size + 1] = dy as f64;
                    }
                    Instruction::Between(first, second) => {
                        // Ax - 0.5Fx - 0.5Sx = 0
                        let first_idx = ids.get_index_of(&first).unwrap();
                        let second_idx = ids.get_index_of(&second).unwrap();

                        row[first_idx] = -0.5;
                        row[second_idx] = -0.5;
                        row[vec_size] = 0.0;
                        row[vec_size + 1] = 0.0;
                    }
                }

                row
            })
            .collect();

        Self { ids, coefficients }
    }
}

enum Instruction {
    At(isize, isize),
    Relative(String, isize, isize),
    Between(String, String),
}

fn parse_instruction(input: &str) -> (String, Instruction) {
    let at_regex = regex!("^([A-Z]+) is at ([0-9]+),([0-9]+)$");
    let relative_regex = regex!("^([A-Z]+) is ([-+][0-9]+),([-+][0-9]+) from ([A-Z]+)$");
    let between_regex = regex!("^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$");

    if let Some(at) = at_regex.captures(input) {
        let id = at.get(1).unwrap().as_str().to_owned();
        let x = at.get(2).unwrap().as_str().parse().unwrap();
        let y = at.get(3).unwrap().as_str().parse().unwrap();

        (id, Instruction::At(x, y))
    } else if let Some(relative) = relative_regex.captures(input) {
        let id = relative.get(1).unwrap().as_str().to_owned();
        let x = relative
            .get(2)
            .unwrap()
            .as_str()
            .trim_start_matches("+")
            .parse()
            .unwrap();
        let y = relative
            .get(3)
            .unwrap()
            .as_str()
            .trim_start_matches("+")
            .parse()
            .unwrap();
        let from = relative.get(4).unwrap().as_str().to_owned();

        (id, Instruction::Relative(from, x, y))
    } else if let Some(between) = between_regex.captures(input) {
        let id = between.get(1).unwrap().as_str().to_owned();
        let first = between.get(2).unwrap().as_str().to_owned();
        let second = between.get(3).unwrap().as_str().to_owned();

        (id, Instruction::Between(first, second))
    } else {
        panic!("Invalid instruction");
    }
}
