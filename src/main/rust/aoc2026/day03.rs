use std::cmp::max;

use advent_of_code::direction_2d::Direction2D;
use advent_of_code::point_2d::Point2D;
use advent_of_code::range_2d::Range2D;
use advent_of_code::sparse_map::SparseMap;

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

    let range = Range2D::new(
        0 as i64..lines.len() as i64,
        0 as i64..lines[0].len() as i64,
    );

    let max_square_length = max(lines.len(), lines[0].len());

    let mut list_positions = Vec::<Point2D<i64>>::new();
    let mut sparse_map = SparseMap::<i64, ForestLocation>::new();

    for (x, line) in map.iter().enumerate() {
        for (y, location) in line.iter().enumerate() {
            if *location == ForestLocation::TREE {
                let position = Point2D::new(x as i64, y as i64);
                sparse_map.insert(position, ForestLocation::TREE);
                list_positions.push(position);
            }
        }
    }

    let mut square_count = 0i64;

    for point in &list_positions {
        let directions = [Direction2D::Up, Direction2D::Right, Direction2D::UpRight];
        for square_length in 1..=max_square_length {
            let other_corners: Vec<Point2D<i64>> = directions
                .iter()
                .map(|d| point.move_in_direction_with_multiplier(d, square_length as i64))
                .collect();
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

    let mut rotated_square_count = 0i64;
    for point in &list_positions {
        for square_length in 1..=max_square_length {
            for rotation in 0..square_length {
                let movements: [Point2D<i64>; 3] = [
                    Point2D::new(rotation as i64, (square_length - rotation) as i64),
                    Point2D::new(
                        (square_length) as i64,
                        square_length as i64 - (rotation * 2) as i64,
                    ),
                    Point2D::new((square_length - rotation) as i64, -(rotation as i64)),
                ];
                if movements
                    .iter()
                    .all(|movement| sparse_map.contains(&(*point + *movement)))
                {
                    rotated_square_count += 1;
                }
            }
        }
    }
    println!("square_count = {}", square_count);
    println!("rotated_square_count = {}", rotated_square_count);
}
