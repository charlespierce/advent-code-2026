#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GridPoint {
    pub x: isize,
    pub y: isize,
}

impl GridPoint {
    pub fn new(x: isize, y: isize) -> Self {
        GridPoint { x, y }
    }

    pub fn from_usize(x: usize, y: usize) -> Self {
        GridPoint {
            x: x as isize,
            y: y as isize,
        }
    }

    pub fn shift(self, dx: isize, dy: isize) -> Self {
        GridPoint {
            x: self.x + dx,
            y: self.y + dy,
        }
    }
}
