use aoc_runner_derive::aoc;
use std::collections::HashMap;

#[aoc(day2, part1)]
fn solve_part1(input: &str) -> usize {
    let mut cur = Waypoint::Red;
    let mut distance = 0;

    let points = input.trim().chars().map(Waypoint::from);

    for point in points {
        distance += cur.distance(point);
        cur = point;
    }

    distance
}

#[aoc(day2, part2)]
fn solve_part2(input: &str) -> usize {
    let mut counts: HashMap<Waypoint, usize> = HashMap::new();

    for chr in input.trim().chars() {
        let point = Waypoint::from(chr);

        *counts.entry(point).or_default() += 1;
    }

    let mut cur = Waypoint::Red;
    let mut distance = 0;

    for next in [
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ] {
        if let Some(count) = counts.remove(&next) {
            distance += cur.distance(next);
            distance += 6 * (count - 1);
            cur = next;
        }
    }

    distance
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Waypoint {
    Red = 0,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        use Waypoint::*;

        match value {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => panic!("Invalid Waypoint"),
        }
    }
}

impl Waypoint {
    fn distance(self, next: Waypoint) -> usize {
        let cur = self as usize;
        let next = next as usize;

        if next <= cur {
            next + 6 - cur
        } else {
            next - cur
        }
    }
}
