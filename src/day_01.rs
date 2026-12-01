use aoc_runner_derive::aoc;

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

struct Entry {
    id: u16,
    count: u16,
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.count.eq(&other.count)
    }
}

impl Eq for Entry {}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.count.partial_cmp(&other.count)
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
    }
}

#[aoc(day1, part1)]
fn solve_part1(input: &str) -> usize {
    let mut ordered = parse_ids(input)
        .into_iter()
        .map(|(id, count)| Entry { id, count })
        .collect::<BinaryHeap<_>>();

    let first = ordered.pop().unwrap();
    let second = ordered.pop().unwrap();
    let third = ordered.pop().unwrap();

    (first.id as usize) * (second.id as usize) * (third.id as usize)
}

#[aoc(day1, part2)]
fn solve_part2(input: &str) -> usize {
    let mut ordered = parse_ids(input)
        .into_iter()
        .map(|(id, count)| Reverse(Entry { id, count }))
        .collect::<BinaryHeap<_>>();

    let first = ordered.pop().unwrap();
    let second = ordered.pop().unwrap();
    let third = ordered.pop().unwrap();

    (first.0.id as usize) * (second.0.id as usize) * (third.0.id as usize)
}

fn parse_ids(input: &str) -> HashMap<u16, u16> {
    let mut result = HashMap::new();

    for line in input.lines() {
        let id = line.parse().unwrap();

        *result.entry(id).or_default() += 1;
    }

    result
}
