use advent_of_code::utils::read_aoc_input;

fn main() {
    let lines = read_aoc_input(2026, 02, 1);
    let program_str: &str = lines[0].as_str();
    // Convert a roygbv encoded string into modulo 6 encoding
    let program_in_modulo: Vec<i64> = program_str
        .chars()
        .into_iter()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unsupported char"),
        } as i64)
        .collect();

    let mut modulo_counts: [i64; 6] = [0, 0, 0, 0, 0, 0];

    let mut current_position = 0i64;

    for next_index_modulo in &program_in_modulo {
        modulo_counts[*next_index_modulo as usize] += 1;
        current_position += 1;
        let current_position_modulo = current_position % 6;
        current_position += (next_index_modulo - current_position_modulo).rem_euclid(6);
    }

    println!("current_position {}", current_position);
    println!("modulo counts {:?}", modulo_counts);

    let mut maximized_distance = 0i64;
    let mut prev_modulo = 0i64;
    let mut current_modulo = 0i64;
    for _ in 0..6 {
        for _ in 0..5 {
            let mut count = modulo_counts[current_modulo as usize];
            if count != 0 {
                let move_to_index = (current_modulo - prev_modulo).rem_euclid(6) as i64;
                if move_to_index == 0 {
                    maximized_distance += 6;
                }
                maximized_distance += move_to_index;
                if count > 1 {
                    count -= 1;
                    maximized_distance += count * 6;
                }
                // clear as it has been used
                modulo_counts[current_modulo as usize] = 0;
                //move to the next iteration
                prev_modulo = current_modulo;
                current_modulo = (current_modulo - 1).rem_euclid(6);
                break;
            }
            current_modulo = (current_modulo - 1).rem_euclid(6);
        }
    }

    println!("maximized_distance {}", maximized_distance);
}
