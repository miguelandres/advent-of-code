use crate::direction_2d::Direction2D;
use num::Num;
use std::{fmt::Display, hash::Hash, ops::Add};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point2D<T>
where
    T: Num + Copy + Eq + Hash,
{
    pub x: T,
    pub y: T,
}

impl<T> Display for Point2D<T>
where
    T: Num + Copy + Eq + Hash + Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl<T> Add for Point2D<T>
where
    T: Num + Copy + Eq + Hash,
{
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl<T> Point2D<T>
where
    T: Num + Copy + Eq + Hash,
{
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub fn move_in_direction(&self, direction: &Direction2D) -> Self {
        self.move_in_direction_with_multiplier(direction, T::one())
    }

    pub fn move_in_direction_with_multiplier(
        &self,
        direction: &Direction2D,
        multiplier: T,
    ) -> Self {
        match direction {
            Direction2D::Down => Self {
                x: self.x,
                y: self.y - multiplier,
            },
            Direction2D::DownLeft => Self {
                x: self.x - multiplier,
                y: self.y - multiplier,
            },
            Direction2D::DownRight => Self {
                x: self.x + multiplier,
                y: self.y - multiplier,
            },
            Direction2D::Up => Self {
                x: self.x,
                y: self.y + multiplier,
            },
            Direction2D::UpLeft => Self {
                x: self.x - multiplier,
                y: self.y + multiplier,
            },

            Direction2D::UpRight => Self {
                x: self.x + multiplier,
                y: self.y + multiplier,
            },
            Direction2D::Left => Self {
                x: self.x - multiplier,
                y: self.y,
            },
            Direction2D::Right => Self {
                x: self.x + multiplier,
                y: self.y,
            },
        }
    }
}
