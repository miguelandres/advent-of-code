use itertools::Itertools;
use std::{collections::HashMap, hash::Hash};

use num::Num;

#[derive(PartialOrd, Ord, PartialEq, Eq, Hash, Clone)]
pub struct GraphEdge<T, N>
where
    T: Hash + Eq + Ord + Clone,
    N: Num + Hash + Eq + Ord + Copy + Clone,
{
    pub cost: N,
    pub source: T,
    pub destination: T,
}

impl<T, N> GraphEdge<T, N>
where
    T: Hash + Eq + Ord + Clone,
    N: Num + Hash + Eq + Ord + Copy + Clone,
{
    pub fn new(source: T, destination: T) -> Self {
        Self::new_with_cost(source, destination, N::one())
    }

    pub fn new_with_cost(source: T, destination: T, cost: N) -> Self {
        Self {
            cost,
            source,
            destination,
        }
    }

    pub fn new_symmetric(source: T, destination: T) -> [Self; 2] {
        Self::new_symmetric_with_cost(source, destination, N::one())
    }

    pub fn new_symmetric_with_cost(source: T, destination: T, cost: N) -> [Self; 2] {
        [
            Self {
                cost,
                source: source.clone(),
                destination: destination.clone(),
            },
            Self {
                cost,
                source: destination.clone(),
                destination: source.clone(),
            },
        ]
    }
}

pub struct GraphNode<T, N>
where
    T: Hash + Eq + Ord + Clone,
    N: Num + Hash + Eq + Ord + Copy + Clone,
{
    pub name: T,
    pub edges: Vec<GraphEdge<T, N>>,
}

impl<T, N> GraphNode<T, N>
where
    T: Hash + Eq + Ord + Clone,
    N: Num + Hash + Eq + Ord + Copy + Clone,
{
    pub fn new(name: T, edges: Vec<GraphEdge<T, N>>) -> Self {
        Self { name, edges }
    }

    pub fn new_with_sorted_edges(name: T, edges: Vec<GraphEdge<T, N>>) -> Self {
        Self {
            name,
            edges: edges.into_iter().sorted().collect_vec(),
        }
    }
}

pub struct Graph<T, N>
where
    T: Hash + Eq + Ord + Clone,
    N: Num + Hash + Eq + Ord + Copy + Clone,
{
    pub nodes: HashMap<T, GraphNode<T, N>>,
}

impl<T, N> Graph<T, N>
where
    T: Hash + Eq + Ord + Clone,
    N: Num + Hash + Eq + Ord + Copy + Clone,
{
    pub fn from_edges<I>(edges: I) -> Self
    where
        I: IntoIterator<Item = GraphEdge<T, N>>,
    {
        let nodes: HashMap<T, GraphNode<T, N>> = edges
            .into_iter()
            .into_group_map_by(|edge| edge.source.clone())
            .into_iter()
            .map(|(source, edges)| (source.clone(), GraphNode::new(source, edges)))
            .collect();
        Self { nodes }
    }
}
