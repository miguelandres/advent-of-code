use std::collections::{HashSet, VecDeque};

use advent_of_code::{
    graph::{Graph, GraphEdge, GraphNode},
    utils::read_aoc_input,
};
use num::integer::sqrt;

fn is_array_border(node: &GraphNode<i64, i64>) -> bool {
    node.edges.len() != 4
}

fn enqueue_neighbors<'a>(
    node: &GraphNode<i64, i64>,
    graph: &'a Graph<i64, i64>,
    next_depth: usize,
    pending_visits: &mut VecDeque<(&'a GraphNode<i64, i64>, usize)>,
    already_queued: &mut HashSet<i64>,
) {
    pending_visits.extend(node.edges.iter().filter_map(|edge| {
        if let None = already_queued.get(&edge.destination) {
            already_queued.insert(edge.destination);
            Some((graph.nodes.get(&edge.destination).unwrap(), next_depth))
        } else {
            None
        }
    }))
}

fn nodes_to_array_border(node: &GraphNode<i64, i64>, graph: &Graph<i64, i64>) -> usize {
    let mut pending_visits: VecDeque<(&GraphNode<i64, i64>, usize)> = VecDeque::from([(node, 1)]);
    let mut already_queued: HashSet<i64> = HashSet::from([node.name]);
    while !pending_visits.is_empty() {
        let (node, depth) = pending_visits.pop_front().unwrap();
        if is_array_border(node) {
            return depth;
        }
        enqueue_neighbors(
            node,
            graph,
            depth + 1,
            &mut pending_visits,
            &mut already_queued,
        );
    }
    panic!("didnt find border");
}

fn main() {
    let edges: HashSet<GraphEdge<i64, i64>> = read_aoc_input(2026, 06, 1)
        .iter()
        .flat_map(|line| {
            let mut split = line.split("-");
            let source = split.next().and_then(|s| s.parse::<i64>().ok()).unwrap();
            let edges: Vec<GraphEdge<i64, i64>> = split
                .next()
                .unwrap()
                .split(",")
                .flat_map(|dest| GraphEdge::new_symmetric(source, dest.parse::<i64>().unwrap()))
                .collect();
            edges
        })
        .collect();

    let graph = Graph::from_edges(edges);
    let square_length = sqrt(graph.nodes.len());
    let expected_nodes_to_array_border = square_length / 2;
    println!(
        "expected_nodes_to_array_border = {}",
        expected_nodes_to_array_border
    );

    for node in graph.nodes.values() {
        if node.edges.len() != 4 {
            continue;
        }
        if let Ok(Some(distance)) = node
            .edges
            .iter()
            .map(|edge| {
                let next_node = graph.nodes.get(&edge.destination).unwrap();
                nodes_to_array_border(next_node, &graph)
            })
            .fold(Ok(None), |acc, distance| match (acc, distance) {
                (Err(_), _) => Err(()),
                (Ok(None), n) => Ok(Some(n)),
                (Ok(Some(x)), n) if x == n => Ok(Some(n)),
                (Ok(Some(_)), _) => Err(()),
            })
        {
            if distance == expected_nodes_to_array_border {
                println!("Found center: {}, distance: {}", node.name, distance);
                break;
            }
            println!("candidate: {}, distance: {}", node.name, distance)
        }
    }
    println!("Finished")
}
