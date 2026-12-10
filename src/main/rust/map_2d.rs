use std::hash::Hash;
use std::ops::{Index, Range};

use num::Num;

use crate::point_2d::Point2D;
use crate::range_2d::Range2D;

pub struct Map2D<T, S = usize>
where
    S: Num + Copy + PartialOrd + Eq + Hash,
{
    map: Vec<Vec<T>>,
    range: Range2D<S, Range<S>>,
}

impl<T, S> Map2D<T, S>
where
    S: Num + Copy + PartialOrd + Eq + Hash + TryFrom<usize> + TryInto<usize>,
{
    pub fn new(map: Vec<Vec<T>>) -> Self {
        let rows = S::try_from(map.len())
            .ok()
            .expect("row count overflows coordinate type");
        let cols = S::try_from(map.first().map_or(0, Vec::len))
            .ok()
            .expect("column count overflows coordinate type");
        let range = Range2D::new(S::zero()..rows, S::zero()..cols);
        Self { map, range }
    }

    pub fn get(&self, position: &Point2D<S>) -> Option<&T> {
        let x: usize = position.x.try_into().ok()?;
        let y: usize = position.y.try_into().ok()?;
        self.map.get(x).and_then(|row| row.get(y))
    }

    pub fn set(&mut self, position: &Point2D<S>, val: T) {
        let x: usize = position.x.try_into().ok().expect("x out of bounds");
        let y: usize = position.y.try_into().ok().expect("y out of bounds");
        self.map[x][y] = val;
    }

    pub fn contains(&self, point: &Point2D<S>) -> bool {
        self.range.contains_point(point)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Point2D<S>, &T)> {
        self.map.iter().enumerate().flat_map(|(x, row)| {
            row.iter().enumerate().map(move |(y, val)| {
                let px = S::try_from(x).ok().unwrap();
                let py = S::try_from(y).ok().unwrap();
                (Point2D::new(px, py), val)
            })
        })
    }
}

impl<T, S> Index<Point2D<S>> for Map2D<T, S>
where
    S: Num + Copy + PartialOrd + Eq + Hash + TryInto<usize>,
{
    type Output = T;

    fn index(&self, position: Point2D<S>) -> &Self::Output {
        let x: usize = position.x.try_into().ok().expect("x out of bounds");
        let y: usize = position.y.try_into().ok().expect("y out of bounds");
        &self.map[x][y]
    }
}
