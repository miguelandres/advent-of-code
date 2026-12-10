use std::collections::HashSet;

use advent_of_code::utils::read_aoc_input;

use crate::Button::Number;

enum Button {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

fn parse_button(button: &str) -> Button {
    let button = button
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap();
    match button {
        "bksp" => Button::Backspace,
        "oct" => Button::Octal,
        _ => {
            if button.starts_with("/") {
                Button::Divide(button.strip_prefix("/").unwrap().parse::<u64>().unwrap())
            } else if button.starts_with("*") {
                Button::Multiply(button.strip_prefix("*").unwrap().parse::<u64>().unwrap())
            } else if button.contains("->") {
                let replace_instructions: Vec<&str> = button.split("->").collect();
                Button::Replace(
                    replace_instructions[0].to_string(),
                    replace_instructions[1].to_string(),
                )
            } else {
                Button::Number(button.parse::<u64>().unwrap())
            }
        }
    }
}

fn press_button(number: u64, button: &Button) -> u64 {
    let expected_result = match button {
        Number(suffix) => format!("{}{}", number, suffix).parse::<u64>().unwrap(),
        Button::Multiply(mult) => number * mult,
        Button::Divide(divisor) => number / divisor,
        Button::Replace(from, to) => number.to_string().replace(from, to).parse::<u64>().unwrap(),
        Button::Octal => format!("{:o}", number).parse::<u64>().unwrap(),
        Button::Backspace => number / 10,
    };
    if expected_result.to_string().len() > 4 {
        number
    } else {
        expected_result
    }
}

fn recurse(
    starting_val: u64,
    buttons_pressed: u64,
    max_buttons_pressed: Option<u64>,
    buttons: &Vec<Button>,
    possible_numbers: &mut HashSet<u64>,
) {
    possible_numbers.insert(starting_val);
    if let Some(max) = max_buttons_pressed
        && buttons_pressed > max
    {
        return;
    }

    let buttons_pressed = buttons_pressed + 1;
    for button in buttons {
        let next_val = press_button(starting_val, button);
        if possible_numbers.contains(&next_val) {
            continue;
        }
        recurse(
            next_val,
            buttons_pressed,
            max_buttons_pressed,
            buttons,
            possible_numbers,
        );
    }
}

fn main() {
    let buttons: Vec<Button> = read_aoc_input(2026, 05, 1)[0]
        .split(" ")
        .map(parse_button)
        .collect();

    let mut possible_numbers: HashSet<u64> = HashSet::new();
    let mut possible_numbers_unlimited: HashSet<u64> = HashSet::new();

    recurse(0, 0, Some(3), &buttons, &mut possible_numbers);
    println!(
        "Sum of numbers {} with maximum 3 presses",
        possible_numbers.iter().sum::<u64>()
    );
    recurse(0, 0, None, &buttons, &mut possible_numbers_unlimited);
    println!(
        "Sum of numbers {} with no limits",
        possible_numbers_unlimited.iter().sum::<u64>()
    );
}
