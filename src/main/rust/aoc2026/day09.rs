use std::collections::VecDeque;

use advent_of_code::{
    direction_2d::DIRECTIONS_WITHOUT_DIAGONALS, map_2d::Map2D, point_2d::Point2D,
    utils::read_aoc_input,
};
use itertools::Itertools;

enum BaseBoardConnection {
    Interrupt,
    Unknown,
    Vertical,
    Horizontal,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

fn all_unknown_positions(map: &Map2D<BaseBoardConnection, i32>) -> VecDeque<Point2D<i32>> {
    map.iter()
        .filter_map(|(pos, val)| match val {
            BaseBoardConnection::Unknown => Some(pos),
            _ => None,
        })
        .collect()
}

fn enqueue_neighbors(
    map: &Map2D<BaseBoardConnection, i32>,
    position: Point2D<i32>,
    queue: &mut VecDeque<Point2D<i32>>,
) {
    let valid_neighbors = DIRECTIONS_WITHOUT_DIAGONALS
        .iter()
        .map(|d| position.move_in_matrix_direction(&d))
        .filter(|p| matches!(map.get(p), Some(BaseBoardConnection::Unknown)))
        .collect_vec();
    queue.extend(valid_neighbors);
}

fn predict(map: &mut Map2D<BaseBoardConnection, i32>) {
    use BaseBoardConnection::*;
    let mut queue: VecDeque<Point2D<i32>> = all_unknown_positions(&map);
    while !queue.is_empty() {
        let position = queue.pop_front().unwrap();
        // Up, Left, Right, Left
        let [up, left, right, down] =
            DIRECTIONS_WITHOUT_DIAGONALS.map(|d| map.get(&position.move_in_matrix_direction(&d)));
        let mut changed = false;
        match (up, left, right, down) {
            // Connection deductions
            (Some(Vertical | DownLeft | DownRight), _, _, Some(Vertical | UpLeft | UpRight)) => {
                changed = true;
                map.set(&position, Vertical);
            }
            (
                _,
                Some(Horizontal | UpRight | DownRight),
                Some(Horizontal | UpLeft | DownLeft),
                _,
            ) => {
                changed = true;
                map.set(&position, Horizontal);
            }
            (
                Some(Vertical | DownLeft | DownRight),
                Some(Horizontal | UpRight | DownRight),
                _,
                _,
            ) => {
                changed = true;
                map.set(&position, UpLeft);
            }
            (Some(Vertical | DownLeft | DownRight), _, Some(Horizontal | UpLeft | DownLeft), _) => {
                changed = true;
                map.set(&position, UpRight);
            }
            (_, Some(Horizontal | UpRight | DownRight), _, Some(Vertical | UpLeft | UpRight)) => {
                changed = true;
                map.set(&position, DownLeft);
            }
            (_, _, Some(Horizontal | UpLeft | DownLeft), Some(Vertical | UpLeft | UpRight)) => {
                changed = true;
                map.set(&position, DownRight);
            }
            // Blocked sides deduction
            (
                None | Some(Interrupt | Horizontal | UpRight | UpLeft),
                _,
                _,
                None | Some(Interrupt | Horizontal | DownLeft | DownRight),
            ) => {
                changed = true;
                map.set(&position, Horizontal);
            }
            (
                _,
                None | Some(Interrupt | Vertical | UpLeft | DownLeft),
                None | Some(Interrupt | Vertical | UpRight | DownRight),
                _,
            ) => {
                changed = true;
                map.set(&position, Vertical);
            }
            (
                None | Some(Interrupt | Horizontal | UpRight | UpLeft),
                None | Some(Interrupt | Vertical | UpLeft | DownLeft),
                _,
                _,
            ) => {
                changed = true;
                map.set(&position, DownRight);
            }
            (
                _,
                _,
                None | Some(Interrupt | Vertical | UpRight | DownRight),
                None | Some(Interrupt | Horizontal | DownLeft | DownRight),
            ) => {
                changed = true;
                map.set(&position, UpLeft);
            }
            (
                None | Some(Interrupt | Horizontal | UpRight | UpLeft),
                _,
                None | Some(Interrupt | Vertical | UpRight | DownRight),
                _,
            ) => {
                changed = true;
                map.set(&position, DownLeft);
            }
            (
                _,
                None | Some(Interrupt | Vertical | UpLeft | DownLeft),
                _,
                None | Some(Interrupt | Horizontal | DownLeft | DownRight),
            ) => {
                changed = true;
                map.set(&position, UpRight);
            }
            (_, _, _, _) => {
                // Do nothing in any other case, unknown.
            }
        }
        if changed {
            enqueue_neighbors(&map, position, &mut queue);
        }
    }
}

fn base_cost_for_connection(connection: &BaseBoardConnection) -> u64 {
    use BaseBoardConnection::*;
    match connection {
        Vertical => 2,
        Horizontal => 3,
        DownRight => 5,
        DownLeft => 7,
        UpRight => 11,
        UpLeft => 13,
        _ => 0,
    }
}

fn position_multiplier(position: &Point2D<i32>) -> u64 {
    1 + 1000 * position.y as u64 + position.x as u64
}

fn main() {
    let lines = read_aoc_input(2026, 09, 1)
        .iter()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '.' => BaseBoardConnection::Unknown,
                    '#' => BaseBoardConnection::Interrupt,
                    'F' => BaseBoardConnection::DownRight,
                    '7' => BaseBoardConnection::DownLeft,
                    'J' => BaseBoardConnection::UpLeft,
                    'L' => BaseBoardConnection::UpRight,
                    '|' => BaseBoardConnection::Vertical,
                    '-' => BaseBoardConnection::Horizontal,
                    _ => panic!("Unknown character"),
                })
                .collect_vec()
        })
        .collect_vec();
    let mut map = Map2D::<BaseBoardConnection, i32>::new(lines);
    predict(&mut map);
    let total_cost: u64 = map
        .iter()
        .map(|(pos, val)| position_multiplier(&pos) * base_cost_for_connection(val))
        .sum();
    println!("total_cost {total_cost}")
}
