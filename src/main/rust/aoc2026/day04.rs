use advent_of_code::utils::read_aoc_input;

fn main() {
    let lines = read_aoc_input(2026, 04, 1);

    let sum_lengths: usize = lines
        .iter()
        .map(|code| min_code_generating_instructions(code))
        .sum();

    let full_code = lines.join("");
    let full_code_instruction_length = min_code_generating_instructions(&full_code);

    println!("Sum Code Lengths: {}", sum_lengths);
    println!(
        "Full code generating Lengths: {}",
        full_code_instruction_length
    );
}

fn min_code_generating_instructions(code: &String) -> usize {
    let code_chars = code.as_bytes();
    let mut working_length = code.len();
    for length in 1..=code.len() {
        let instruction_length_works = (0..length).all(|modulo| {
            let mut index = modulo;
            let mut matches = true;
            let mut existing_color = None;
            while index < code_chars.len() && matches {
                match (code_chars[index], existing_color) {
                    (b'?', _) => {}
                    (color, None) => existing_color = Some(color),
                    (color, Some(existing)) if color == existing => {}
                    (color, Some(existing)) if color != existing => matches = false,
                    _ => panic!("unknown"),
                }
                index += length
            }
            matches
        });
        if instruction_length_works {
            working_length = length;
            break;
        }
    }
    working_length
}
