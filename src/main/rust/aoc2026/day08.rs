use advent_of_code::utils::read_aoc_input;

fn get_password(seed: &[char], start: usize, length: usize) -> String {
    let from = start - 1;
    let to = from + length;
    (from..to)
        .map(|i| password_letter_at_index(seed, i))
        .collect()
}

fn password_letter_at_index(seed: &[char], mut index: usize) -> char {
    let size = seed.len();

    while index >= size {
        index -= size;
        let n = (1 + 8 * index).isqrt().div_ceil(2);
        let sum = n * (n - 1) / 2;

        index = 2 * (n - 1) - (index - sum);
    }

    seed[index]
}

fn main() {
    let lines = read_aoc_input(2026, 08, 1);
    let seed: Vec<char> = lines[0].strip_prefix("Seed: ").unwrap().chars().collect();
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

    let result: String = get_password(&seed, start, length);
    println!("Part 1 {result}");
    let result: String = get_password(&seed, start + 100_000_000_000_000, length);
    println!("Part 2 {result}");
}
