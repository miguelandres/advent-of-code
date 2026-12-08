use std::collections::HashMap;

use advent_of_code::utils::read_aoc_input;

struct ContainerInfo {
    id: u32,
    count: u32,
}

fn main() {
    let lines = read_aoc_input(2026, 01, 1);
    let ids = lines.iter().map(|s| s.parse::<u32>().unwrap());
    let mut map: HashMap<u32, ContainerInfo> = HashMap::new();
    ids.for_each(|id| {
        map.entry(id)
            .or_insert(ContainerInfo { id, count: 0 })
            .count += 1;
    });
    let mut values = map.values().collect::<Vec<&ContainerInfo>>();
    values.sort_by(|a, b| b.count.cmp(&a.count));
    let part1 = values
        .iter()
        .take(3)
        .map(|container_info| container_info.id)
        .fold(1u64, |acc: u64, item| acc * (item as u64));
    let part2 = values
        .iter()
        .rev()
        .take(3)
        .map(|container_info| container_info.id)
        .fold(1u64, |acc: u64, item| acc * (item as u64));
    println!("part1 = {}", part1);
    println!("part2 = {}", part2);
}
