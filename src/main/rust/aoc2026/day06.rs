use std::collections::{HashMap, HashSet, VecDeque};

use advent_of_code::{
    graph::{Graph, GraphEdge, GraphNode},
    point_2d::Point2D,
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

fn bfs_distances(start: i64, graph: &Graph<i64, i64>) -> HashMap<i64, i64> {
    let mut dist = HashMap::from([(start, 0i64)]);
    let mut queue = VecDeque::from([start]);
    while let Some(u) = queue.pop_front() {
        let d = dist[&u];
        for edge in &graph.nodes[&u].edges {
            if !dist.contains_key(&edge.destination) {
                dist.insert(edge.destination, d + 1);
                queue.push_back(edge.destination);
            }
        }
    }
    dist
}

fn reconstruct_local_grid(graph: &Graph<i64, i64>, side: i64) -> HashMap<i64, Point2D<i64>> {
    let corners: Vec<i64> = graph
        .nodes
        .values()
        .filter(|n| n.edges.len() == 2)
        .map(|n| n.name)
        .collect();

    let c0 = corners[0];
    let d0 = bfs_distances(c0, graph);
    let c1 = *corners
        .iter()
        .find(|&&c| d0[&c] == side - 1)
        .expect("adjacent corner not found");
    let d1 = bfs_distances(c1, graph);

    graph
        .nodes
        .keys()
        .map(|&id| {
            let r = (d0[&id] + d1[&id] - (side - 1)) / 2;
            let c = (d0[&id] - d1[&id] + (side - 1)) / 2;
            (id, Point2D::new(r, c))
        })
        .collect()
}

fn solve_part2(
    graph: &Graph<i64, i64>,
    side: i64,
    anchors: [(i64, Point2D<i64>); 3],
    target_id: i64,
) -> Point2D<i64> {
    let local = reconstruct_local_grid(graph, side);
    let [(id1, t1), (id2, t2), (id3, t3)] = anchors;
    let (l1, l2, l3, lt) = (local[&id1], local[&id2], local[&id3], local[&target_id]);

    let transforms: [fn(i64, i64) -> (i64, i64); 8] = [
        |x, y| (x, y),
        |x, y| (x, -y),
        |x, y| (-x, y),
        |x, y| (-x, -y),
        |x, y| (y, x),
        |x, y| (y, -x),
        |x, y| (-y, x),
        |x, y| (-y, -x),
    ];

    let apply = |t: fn(i64, i64) -> (i64, i64), p: Point2D<i64>| {
        let (dx, dy) = t(p.x - l1.x, p.y - l1.y);
        Point2D::new(t1.x + dx, t1.y + dy)
    };

    for transform in transforms {
        if apply(transform, l2) == t2 && apply(transform, l3) == t3 {
            return apply(transform, lt);
        }
    }
    panic!("No valid orientation found for the given anchors");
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
    // Part 2: pin lights 1, 2, 3 to their known coordinates and find light 2026
    let anchors = [
        (1, Point2D::new(47, 30)),
        (2, Point2D::new(29, 59)),
        (3, Point2D::new(56, 35)),
    ];
    let target_pos = solve_part2(&graph, square_length as i64, anchors, 2026);
    println!("Part 2 (light 2026): {},{}", target_pos.x, target_pos.y);

    println!("Finished")
}
