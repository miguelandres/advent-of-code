use crate::direction_2d::Direction2D;
use num::Num;
use std::{
    fmt::{Debug, Display},
    ops::{Add, Sub},
    str::FromStr,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point2D<T> {
    pub x: T,
    pub y: T,
}

impl<T: Display> Display for Point2D<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl<T: Add<Output = T>> Add for Point2D<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl<T: Sub<Output = T>> Sub for Point2D<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl<T> Point2D<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T> Point2D<T>
where
    T: FromStr,
    T::Err: Debug,
{
    pub fn from_str(s: &str) -> Self {
        Self::from_str_with_separator(s, ",")
    }

    pub fn from_str_with_separator(s: &str, separator: &str) -> Self {
        let parts = s.split_once(separator).unwrap();
        Self {
            x: parts.0.trim().parse::<T>().unwrap(),
            y: parts.1.trim().parse::<T>().unwrap(),
        }
    }
}

impl<T> Point2D<T>
where
    T: Num + Copy,
{
    pub fn move_in_direction(&self, direction: &Direction2D) -> Self {
        self.move_in_direction_with_multiplier(direction, T::one())
    }

    pub fn move_in_matrix_direction(&self, direction: &Direction2D) -> Self {
        self.move_in_matrix_direction_with_multiplier(direction, T::one())
    }

    pub fn move_in_matrix_direction_with_multiplier(
        &self,
        direction: &Direction2D,
        multiplier: T,
    ) -> Self {
        match direction {
            Direction2D::Down => Self {
                x: self.x + multiplier,
                y: self.y,
            },
            Direction2D::DownLeft => Self {
                x: self.x + multiplier,
                y: self.y - multiplier,
            },
            Direction2D::DownRight => Self {
                x: self.x + multiplier,
                y: self.y + multiplier,
            },
            Direction2D::Up => Self {
                x: self.x - multiplier,
                y: self.y,
            },
            Direction2D::UpLeft => Self {
                x: self.x - multiplier,
                y: self.y - multiplier,
            },

            Direction2D::UpRight => Self {
                x: self.x - multiplier,
                y: self.y + multiplier,
            },
            Direction2D::Left => Self {
                x: self.x,
                y: self.y - multiplier,
            },
            Direction2D::Right => Self {
                x: self.x,
                y: self.y + multiplier,
            },
        }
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

    pub fn mid_point(&self, other: &Self) -> Self {
        let two = T::one() + T::one();
        Self {
            x: (self.x + other.x) / two,
            y: (self.y + other.y) / two,
        }
    }

    pub fn translate(&self, other: &Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}
