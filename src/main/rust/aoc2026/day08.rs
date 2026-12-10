use advent_of_code::utils::read_aoc_input;

fn simulate(input: &str, step: usize) -> String {
    let start = step - 1;
    let mut selected_chars: Vec<char> = input.chars().skip(start).take(step).collect();
    selected_chars.reverse();
    let append: String = selected_chars.into_iter().collect();
    format!("{input}{append}")
}

fn get_password(mut seed: String, start: usize, length: usize) -> String {
    for step in 1.. {
        if seed.len() >= start - 1 + length {
            break;
        }
        seed = simulate(&seed, step);
    }

    seed.chars().skip(start - 1).take(length).collect()
}

fn main() {
    let lines = read_aoc_input(2026, 08, 0);
    let mut seed = lines[0].strip_prefix("Seed: ").unwrap().to_string();
    let start = lines[1]
        .strip_prefix("Password start: ")
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();
    let length = lines[2]
        .strip_prefix("Password length: ")
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();

    for step in 1.. {
        if seed.len() >= start - 1 + length {
            break;
        }
        seed = simulate(&seed, step);
    }

    let result: String = get_password(seed.clone(), start, length);
    println!("Part 1 {result}");
    let result: String = get_password(seed.clone(), start + 100_000_000_000_000, length);
    println!("Part 2 {result}");
}
