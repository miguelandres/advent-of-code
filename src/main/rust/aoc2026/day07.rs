use std::collections::HashMap;

use advent_of_code::{point_2d::Point2D, utils::read_aoc_input};
use itertools::Itertools;

#[derive(Clone)]
enum LocationInstruction {
    At(Point2D<i64>),
    Between(String, String),
    Translated(String, Point2D<i64>),
}

fn parse_instruction(s: &String) -> (String, LocationInstruction) {
    let parts = s.split_once(" is ").unwrap();
    let name = parts.0.to_string();
    let instruction_str = parts.1;
    if let Some(instruction_str) = instruction_str.strip_prefix("at ") {
        (
            name,
            LocationInstruction::At(Point2D::from_str(instruction_str)),
        )
    } else if let Some(instruction_str) = instruction_str
        .strip_prefix("between ")
        .and_then(|s| s.split_once(" and "))
    {
        (
            name,
            LocationInstruction::Between(
                instruction_str.0.to_string(),
                instruction_str.1.to_string(),
            ),
        )
    } else if let Some(parts) = instruction_str.split_once(" from ") {
        (
            name,
            LocationInstruction::Translated(parts.1.to_string(), Point2D::from_str(parts.0)),
        )
    } else {
        panic!("unparseable instruction")
    }
}

fn resolve_exhaustive(
    original_instructions: &mut Vec<(String, LocationInstruction)>,
    resolved_instructions: &mut HashMap<String, Point2D<i64>>,
) {
    let mut run = true;
    while run && !original_instructions.is_empty() {
        run = false;
        // copy so that we can mutate original instructions
        let all_pending = original_instructions
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect_vec();
        original_instructions.clear();
        for (key, val) in all_pending {
            let known_location_for_key = resolved_instructions.get(&key).copied();
            match (known_location_for_key, val.clone()) {
                (None, LocationInstruction::At(point)) => {
                    // Shouldn't happen but, whatever,if it does:
                    resolved_instructions.insert(key.clone(), point.clone());
                    run = true;
                }
                (Some(_), LocationInstruction::At(_)) => {
                    // Already existing, noop
                }
                (None, LocationInstruction::Between(id_1, id_2)) => {
                    match (
                        resolved_instructions.get(&id_1).copied(),
                        resolved_instructions.get(&id_2).copied(),
                    ) {
                        (Some(p1), Some(p2)) => {
                            resolved_instructions.insert(key.to_string(), p1.mid_point(&p2));
                            //This instruction is completed now.
                            run = true;
                        }
                        (_, _) => {
                            // There are 2+ unknowns here, do nothing.
                            original_instructions.push((key.clone(), val.clone()));
                        }
                    }
                }
                (Some(loc_for_key), LocationInstruction::Between(id_1, id_2)) => {
                    match (
                        resolved_instructions.get(&id_1).copied(),
                        resolved_instructions.get(&id_2).copied(),
                    ) {
                        (Some(_), Some(_)) => {
                            // Nothing to do here
                            // This instruction is completed now
                        }
                        (Some(existing_p), None) => {
                            let unknown_p = Point2D::<i64>::new(
                                loc_for_key.x * 2 - existing_p.x,
                                loc_for_key.y * 2 - existing_p.y,
                            );
                            resolved_instructions.insert(id_2.to_string(), unknown_p);
                            run = true;
                        }
                        (None, Some(existing_p)) => {
                            let unknown_p = Point2D::<i64>::new(
                                loc_for_key.x * 2 - existing_p.x,
                                loc_for_key.y * 2 - existing_p.y,
                            );
                            resolved_instructions.insert(id_1.to_string(), unknown_p);
                            run = true;
                        }
                        (None, None) => {
                            // NOP
                            // Readd this instruction since it's still pending
                            original_instructions.push((key.clone(), val.clone()));
                        }
                    }
                }
                (None, LocationInstruction::Translated(other_id, translation)) => {
                    if let Some(loc_for_other) = resolved_instructions.get(&other_id).copied() {
                        resolved_instructions.insert(key.clone(), loc_for_other + translation);
                        run = true;
                    } else {
                        original_instructions.push((key.clone(), val.clone()));
                    }
                }
                (Some(loc_for_key), LocationInstruction::Translated(other_id, translation)) => {
                    if let None = resolved_instructions.get(&other_id) {
                        resolved_instructions.insert(other_id, loc_for_key - translation);
                        run = true;
                    }
                }
            }
        }
    }
}

fn main() {
    let instructions = read_aoc_input(2026, 07, 1)
        .iter()
        .map(parse_instruction)
        .collect_vec();
    let (resolved_raw, mut original_instructions): (
        Vec<(String, LocationInstruction)>,
        Vec<(String, LocationInstruction)>,
    ) = instructions
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .partition(|(_, v)| matches!(v, LocationInstruction::At(_)));
    let mut resolved_instructions: HashMap<String, Point2D<i64>> = resolved_raw
        .into_iter()
        .map(|(k, v)| match v {
            LocationInstruction::At(point) => (k, point),
            _ => panic!("not a point in resolved_instructions"),
        })
        .collect();

    resolve_exhaustive(&mut original_instructions, &mut resolved_instructions);
    let result = resolved_instructions["SHOVEL"];
    println!("{}", result);

    // This crashes, do I need to solve linear equations? ugh
    let result = resolved_instructions["X"];
    println!("{}", result);
}
