use aoc_runner_derive::aoc;

use crate::utils::GridPoint;
use std::collections::HashSet;

#[aoc(day3, part1)]
fn solve_part1(input: &str) -> usize {
    Forest::parse(input).count_aligned_squares()
}

#[aoc(day3, part2)]
fn solve_part2(input: &str) -> usize {
    Forest::parse(input).count_squares()
}

struct Forest {
    trees: HashSet<GridPoint>,
    width: isize,
    height: isize,
}

impl Forest {
    fn parse(input: &str) -> Self {
        let mut width = 0;
        let mut height = 0;
        let mut trees = HashSet::new();

        for (y, line) in input.trim().lines().enumerate() {
            if y + 1 > height {
                height = y + 1;
            }

            for (x, chr) in line.char_indices() {
                if x + 1 > width {
                    width = x + 1;
                }

                if chr == '#' {
                    trees.insert(GridPoint::from_usize(x, y));
                }
            }
        }

        Forest {
            trees,
            width: width as isize,
            height: width as isize,
        }
    }

    fn count_aligned_squares(&self) -> usize {
        let smallest = self.width.min(self.height);
        (1..smallest)
            .into_iter()
            .map(|size| self.count_squares_with_offset(size, 0))
            .sum()
    }

    fn count_squares(&self) -> usize {
        (1..self.width)
            .into_iter()
            .flat_map(|dx| {
                (0..(self.height - dx))
                    .into_iter()
                    .map(move |dy| self.count_squares_with_offset(dx, dy))
            })
            .sum()
    }

    fn count_squares_with_offset(&self, dx: isize, dy: isize) -> usize {
        let mut count = 0;

        for x in dy..(self.width - dx) {
            for y in 0..(self.height - dx - dy) {
                let top_left = GridPoint::new(x, y);
                let top_right = top_left.shift(dx, dy);
                let bottom_right = top_right.shift(-dy, dx);
                let bottom_left = bottom_right.shift(-dx, -dy);

                if self.trees.contains(&top_left)
                    && self.trees.contains(&top_right)
                    && self.trees.contains(&bottom_left)
                    && self.trees.contains(&bottom_right)
                {
                    count += 1;
                }
            }
        }

        count
    }
}
