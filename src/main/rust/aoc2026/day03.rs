use advent_of_code::direction_2d::Direction2D;
use advent_of_code::point_2d::Point2D;
use advent_of_code::range_2d::Range2D;
use advent_of_code::sparse_map::SparseMap;
use itertools::Itertools;

use advent_of_code::utils::read_aoc_input;

#[derive(PartialEq)]
enum ForestLocation {
    GROUND,
    TREE,
}

fn main() {
    let lines = read_aoc_input(2026, 03, 1);
    let map: Vec<Vec<ForestLocation>> = lines
        .iter()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => ForestLocation::TREE,
                    '.' => ForestLocation::GROUND,
                    _ => panic!("Unsupported map"),
                })
                .collect::<Vec<ForestLocation>>()
        })
        .collect();

    let range = Range2D::new(0..lines.len(), 0..lines[0].len());
    let mut list_positions = Vec::<Point2D<usize>>::new();
    let mut sparse_map = SparseMap::<usize, ForestLocation>::new();

    for (x, line) in map.iter().enumerate() {
        for (y, location) in line.iter().enumerate() {
            if *location == ForestLocation::TREE {
                let position = Point2D::new(x, y);
                sparse_map.insert(position, ForestLocation::TREE);
                list_positions.push(position);
            }
        }
    }

    let mut square_count = 0u64;

    for point in list_positions {
        let mut square_length = 0 as usize;
        let directions = vec![Direction2D::Up, Direction2D::Right, Direction2D::UpRight];
        loop {
            square_length += 1;
            let other_corners: Vec<Point2D<usize>> = directions
                .iter()
                .map(|d| point.move_in_direction_with_multiplier(d, square_length))
                .collect_vec();
            if other_corners
                .iter()
                .any(|corner| !range.contains_point(corner))
            {
                break;
            }
            if other_corners
                .iter()
                .all(|corner| sparse_map.contains(corner))
            {
                square_count += 1;
            }
        }
    }
    println!("square_count = {}", square_count);
}
