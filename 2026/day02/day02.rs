use std::collections::HashMap;
use std::fs;

const WAYPOINTS: &str = "roygbvroygbv";

fn main() {
    let input_path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = &fs::read_to_string(input_path).expect("input file should be present");
    let program = input
        .lines()
        .next()
        .expect("input should have some content");

    let sol1 = solve_part1(program);
    println!("p1: {sol1}");

    let sol2 = solve_part2(program);
    println!("p2: {sol2}");
}

fn solve_part1(program: &str) -> usize {
    let mut position = 0;

    for instruction in program.chars() {
        let offset = position % (WAYPOINTS.len() / 2) + 1;
        let add = WAYPOINTS[offset..].find(instruction).expect("WTF");

        position += add + 1;
    }

    position
}

fn solve_part2(program: &str) -> usize {
    // we start on a red waypoint; this is the reverse order of the waypoints,
    // meaning the farthest one is now the first one we can find here.
    const FAR: &str = "vbgyo";

    // the theoretical maxium is D = 6n -- for 18 instructions, that is 18 * 6 = 108.
    // we will subtract our initial deficit from that theoretical maxium.
    // Further, we cannot have an initial deficit of 6.
    //
    // We find the first instruction that gives us some initial deficit and record that.
    let mut initial_deficit = 5;
    for c in FAR.chars() {
        if program.contains(c) {
            break;
        }

        initial_deficit -= 1;
    }

    program.len() * 6 - initial_deficit
}
