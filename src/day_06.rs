use aoc_runner_derive::aoc;

use crate::utils::GridPoint;
use std::collections::{HashMap, HashSet, VecDeque};

#[aoc(day6, part1)]
fn solve_part1(input: &str) -> usize {
    let graph = Graph::from(input);
    let index = ((graph.connections.keys().count() as f64).sqrt().floor() as isize) / 2;
    let (_, point_to_id) = graph.assign_coords();

    point_to_id
        .get(&GridPoint::new(index, index))
        .copied()
        .unwrap()
        .0
}

#[aoc(day6, part2)]
fn solve_part2(input: &str) -> &'static str {
    let graph = Graph::from(input);
    let (id_to_point, _) = graph.assign_coords();

    println!("(1): {:?}", id_to_point.get(&Id(1)).unwrap());
    println!("(2): {:?}", id_to_point.get(&Id(2)).unwrap());
    println!("(3): {:?}", id_to_point.get(&Id(3)).unwrap());
    println!("(2026): {:?}", id_to_point.get(&Id(2026)).unwrap());

    // Manually inspected for necessary transformations
    "43,54"
}

struct Graph {
    connections: HashMap<Id, HashSet<Id>>,
}

impl Graph {
    fn neighbors(&self, current: Id) -> impl Iterator<Item = Id> {
        self.connections
            .get(&current)
            .into_iter()
            .flat_map(|list| list.iter().copied())
    }

    fn corners(&self) -> impl Iterator<Item = Id> {
        self.connections.iter().filter_map(|(id, neighbors)| {
            if neighbors.len() == 2 {
                Some(*id)
            } else {
                None
            }
        })
    }

    fn edges(&self) -> impl Iterator<Item = Id> {
        self.connections.iter().filter_map(|(id, neighbors)| {
            if neighbors.len() == 3 {
                Some(*id)
            } else {
                None
            }
        })
    }

    fn assign_coords(self) -> (HashMap<Id, GridPoint>, HashMap<GridPoint, Id>) {
        let mut found = HashMap::new();
        let mut assigned = HashMap::new();

        let corners = self.corners().collect::<HashSet<_>>();
        let edges = self.edges().collect::<HashSet<_>>();

        let mut bulk = VecDeque::new();

        // First, assign the corners & edges
        let first = corners.iter().next().copied().unwrap();
        let mut dir = Direction::Right;
        let mut point = GridPoint::new(0, 0);
        found.insert(first, point);
        assigned.insert(point, first);
        point = dir.shift(point);
        let mut next = self.neighbors(first).next().clone();

        while let Some(id) = next {
            found.insert(id, point);
            assigned.insert(point, id);

            next = None;
            for neighbor in self.neighbors(id) {
                if found.contains_key(&neighbor) {
                    continue;
                }

                if edges.contains(&neighbor) {
                    point = dir.shift(point);
                    next = Some(neighbor);
                    continue;
                }

                if corners.contains(&neighbor) {
                    point = dir.shift(point);
                    next = Some(neighbor);
                    dir = match dir {
                        Direction::Right => Direction::Down,
                        Direction::Down => Direction::Left,
                        Direction::Left => Direction::Up,
                        Direction::Up => Direction::Right,
                    };
                    continue;
                }

                bulk.push_back(neighbor);
            }
        }

        while let Some(id) = bulk.pop_front() {
            if found.contains_key(&id) {
                continue;
            }

            let mut have_point = None;
            for neighbor in self.neighbors(id) {
                match found.get(&neighbor).copied() {
                    Some(pt) => match have_point {
                        None => {
                            have_point = Some(pt);
                        }
                        Some(already) => {
                            let mut possibles = Vec::new();
                            if pt.x == already.x {
                                possibles.push(GridPoint::new(pt.x, (pt.y + already.y) / 2));
                            } else if pt.y == already.y {
                                possibles.push(GridPoint::new((pt.x + already.x) / 2, pt.y));
                            } else {
                                possibles.push(GridPoint::new(pt.x, already.y));
                                possibles.push(GridPoint::new(already.x, pt.y));
                            }

                            for possible in possibles {
                                if !assigned.contains_key(&possible) {
                                    found.insert(id, possible);
                                    assigned.insert(possible, id);
                                    break;
                                }
                            }
                        }
                    },
                    None => {
                        bulk.push_back(neighbor);
                    }
                }
            }
        }

        (found, assigned)
    }
}

impl From<&str> for Graph {
    fn from(value: &str) -> Self {
        let mut connections: HashMap<Id, HashSet<Id>> = HashMap::new();

        for line in value.trim().lines() {
            let (first_str, rest_str) = line.split_once("-").unwrap();
            let first = Id::from(first_str);

            for id_str in rest_str.split(",") {
                let other = Id::from(id_str);

                connections.entry(first).or_default().insert(other);
                connections.entry(other).or_default().insert(first);
            }
        }

        Self { connections }
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn shift(self, point: GridPoint) -> GridPoint {
        match self {
            Direction::Left => point.shift(-1, 0),
            Direction::Right => point.shift(1, 0),
            Direction::Up => point.shift(0, -1),
            Direction::Down => point.shift(0, 1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Id(usize);

impl From<&str> for Id {
    fn from(value: &str) -> Self {
        Id(value.parse().unwrap())
    }
}
