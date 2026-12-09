use crate::point_2d::Point2D;
use num::Num;
use std::hash::Hash;
use std::{collections::HashMap, ops::Index};

pub struct SparseMap<K, V>
where
    K: Num + Copy + Eq + Hash,
{
    map: HashMap<Point2D<K>, V>,
}

impl<K, V> SparseMap<K, V>
where
    K: Num + Copy + Eq + Hash,
{
    pub fn new() -> Self {
        let map = HashMap::<Point2D<K>, V>::new();
        Self { map }
    }

    pub fn insert(&mut self, position: Point2D<K>, value: V) {
        self.map.insert(position, value);
    }

    pub fn contains(&self, position: &Point2D<K>) -> bool {
        self.map.contains_key(&position)
    }

    pub fn get(&self, position: &Point2D<K>) -> Option<&V> {
        self.map.get(&position)
    }
}

impl<K, V> Default for SparseMap<K, V>
where
    K: Num + Copy + Eq + Hash,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> Index<Point2D<K>> for SparseMap<K, V>
where
    K: Num + Copy + Eq + Hash,
{
    type Output = V;

    fn index(&self, position: Point2D<K>) -> &Self::Output {
        &self.map[&position]
    }
}
