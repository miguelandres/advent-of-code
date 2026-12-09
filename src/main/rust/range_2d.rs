use std::hash::Hash;
use std::marker::PhantomData;
use std::ops::RangeBounds;

use num::Num;

use crate::point_2d::Point2D;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Range2D<T, RX, RY = RX>
where
    T: Num + Copy + PartialOrd + Eq + Hash,
    RX: RangeBounds<T>,
    RY: RangeBounds<T>,
{
    pub range_x: RX,
    pub range_y: RY,
    _marker: PhantomData<T>,
}

impl<T, RX, RY> Range2D<T, RX, RY>
where
    T: Num + Copy + PartialOrd + Eq + Hash,
    RX: RangeBounds<T>,
    RY: RangeBounds<T>,
{
    pub fn new(range_x: RX, range_y: RY) -> Self {
        Self {
            range_x,
            range_y,
            _marker: PhantomData,
        }
    }

    pub fn contains_coordinates(&self, x: T, y: T) -> bool {
        self.range_x.contains(&x) && self.range_y.contains(&y)
    }
    pub fn contains_point(&self, point: &Point2D<T>) -> bool {
        self.range_x.contains(&point.x) && self.range_y.contains(&point.y)
    }
}
