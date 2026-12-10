use std::collections::{BTreeMap, BTreeSet, HashMap};

use advent_of_code::{point_2d::Point2D, utils::read_aoc_input};
use num::{BigRational, FromPrimitive, ToPrimitive, Zero};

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
        panic!("unparseable instruction: {s}")
    }
}

struct LinearRow {
    coeffs: BTreeMap<usize, BigRational>,
    rhs_x: BigRational,
    rhs_y: BigRational,
}

fn add_coeff(coeffs: &mut BTreeMap<usize, BigRational>, col: usize, delta: i64) {
    let entry = coeffs.entry(col).or_insert_with(BigRational::zero);
    *entry += BigRational::from_i64(delta).unwrap();
    if entry.is_zero() {
        coeffs.remove(&col);
    }
}

/// Solves the linear system defined by `instructions` for `target` via sparse Gaussian elimination.
/// Putting `target` in the last column guarantees that if `target` is uniquely determined,
/// its pivot row has no other non-zero columns (`1 * target = (rhs_x, rhs_y)`).
fn solve_for_target(instructions: &[(String, LocationInstruction)], target: &str) -> Point2D<i64> {
    let mut all_vars: BTreeSet<&str> = BTreeSet::new();
    for (lhs, instr) in instructions {
        all_vars.insert(lhs.as_str());
        match instr {
            LocationInstruction::At(_) => {}
            LocationInstruction::Between(a, b) => {
                all_vars.insert(a.as_str());
                all_vars.insert(b.as_str());
            }
            LocationInstruction::Translated(src, _) => {
                all_vars.insert(src.as_str());
            }
        }
    }

    assert!(
        all_vars.remove(target),
        "target {target} not found in input"
    );
    let mut var_to_col: HashMap<&str, usize> = all_vars
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, i))
        .collect();
    let target_col = var_to_col.len();
    var_to_col.insert(target, target_col);

    let mut pivots: HashMap<usize, LinearRow> = HashMap::new();

    for (lhs, instr) in instructions {
        let mut coeffs = BTreeMap::new();
        let (rhs_x, rhs_y) = match instr {
            LocationInstruction::At(p) => {
                add_coeff(&mut coeffs, var_to_col[lhs.as_str()], 1);
                (
                    BigRational::from_i64(p.x).unwrap(),
                    BigRational::from_i64(p.y).unwrap(),
                )
            }
            LocationInstruction::Between(a, b) => {
                add_coeff(&mut coeffs, var_to_col[lhs.as_str()], 2);
                add_coeff(&mut coeffs, var_to_col[a.as_str()], -1);
                add_coeff(&mut coeffs, var_to_col[b.as_str()], -1);
                (BigRational::zero(), BigRational::zero())
            }
            LocationInstruction::Translated(src, d) => {
                add_coeff(&mut coeffs, var_to_col[lhs.as_str()], 1);
                add_coeff(&mut coeffs, var_to_col[src.as_str()], -1);
                (
                    BigRational::from_i64(d.x).unwrap(),
                    BigRational::from_i64(d.y).unwrap(),
                )
            }
        };

        let mut row = LinearRow {
            coeffs,
            rhs_x,
            rhs_y,
        };

        while let Some((&col, coeff)) = row.coeffs.first_key_value() {
            let factor = coeff.clone();
            if let Some(pivot) = pivots.get(&col) {
                for (&p_col, p_val) in &pivot.coeffs {
                    let entry = row.coeffs.entry(p_col).or_insert_with(BigRational::zero);
                    *entry -= &factor * p_val;
                    if entry.is_zero() {
                        row.coeffs.remove(&p_col);
                    }
                }
                row.rhs_x -= &factor * &pivot.rhs_x;
                row.rhs_y -= &factor * &pivot.rhs_y;
            } else {
                for val in row.coeffs.values_mut() {
                    *val /= &factor;
                }
                row.rhs_x /= &factor;
                row.rhs_y /= &factor;
                pivots.insert(col, row);
                break;
            }
        }
    }

    let solution = pivots
        .get(&target_col)
        .unwrap_or_else(|| panic!("{target} is underdetermined by the given instructions"));
    assert!(
        solution.rhs_x.is_integer() && solution.rhs_y.is_integer(),
        "non-integer solution for {target}: ({}, {})",
        solution.rhs_x,
        solution.rhs_y
    );

    Point2D::new(
        solution.rhs_x.to_integer().to_i64().unwrap(),
        solution.rhs_y.to_integer().to_i64().unwrap(),
    )
}

fn main() {
    let instructions: Vec<(String, LocationInstruction)> = read_aoc_input(2026, 07, 1)
        .iter()
        .map(parse_instruction)
        .collect();

    let shovel = solve_for_target(&instructions, "SHOVEL");
    println!("Part 1 (SHOVEL): {},{}", shovel.x, shovel.y);

    let x = solve_for_target(&instructions, "X");
    println!("Part 2 (X): {},{}", x.x, x.y);
}
