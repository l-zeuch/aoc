use std::cmp;
use std::collections::HashMap;
use std::fs;
use std::str::Lines;

fn main() {
    let input_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../input.txt");
    let input = &fs::read_to_string(input_path).expect("input file should be present");
    let lines = input.lines();

    let parsed = parse_and_sort(lines);

    let sol1 = solve_part1(&parsed);
    println!("{sol1}");
    let sol2 = solve_part2(&parsed);
    println!("{sol2}");
}

fn parse_and_sort(input: Lines) -> Vec<(i32, i32)> {
    let mut records: HashMap<i32, i32> = HashMap::new();
    for line in input {
        let id = line.parse::<i32>().expect("NaN");
        *records.entry(id).or_default() += 1;
    }

    let mut entries: Vec<_> = records.into_iter().collect();
    entries.sort_by_key(|entry| cmp::Reverse(entry.1));

    entries
}

fn solve_part1(entries: &[(i32, i32)]) -> i32 {
    entries.into_iter().take(3).map(|(key, _)| key).product()
}

fn solve_part2(entries: &[(i32, i32)]) -> i32 {
    entries
        .into_iter()
        .rev()
        .take(3)
        .map(|(key, _)| key)
        .product()
}
