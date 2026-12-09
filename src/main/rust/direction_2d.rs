#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction2D {
    Up,
    UpRight,
    Right,
    DownRight,
    Down,
    DownLeft,
    Left,
    UpLeft,
}

pub const DIRECTIONS_WITH_DIAGONALS: [Direction2D; 8] = [
    Direction2D::Up,
    Direction2D::UpRight,
    Direction2D::Right,
    Direction2D::DownRight,
    Direction2D::Down,
    Direction2D::DownLeft,
    Direction2D::Left,
    Direction2D::UpLeft,
];

pub const DIRECTIONS_WITHOUT_DIAGONALS: [Direction2D; 4] = [
    Direction2D::Up,
    Direction2D::Right,
    Direction2D::Left,
    Direction2D::Down,
];
