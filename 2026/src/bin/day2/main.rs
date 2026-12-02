use y2026::*;

fn part1(program: &str) -> usize {
    let mut waypoints = String::new();
    let mut prev: usize = 0;
    let mut travel_distance: usize = 0;

    for ch in std::iter::once('r').chain(program.chars()) {
        let i = match waypoints.find(ch) {
            Some(i) => i,
            None => {
                waypoints.push_str("roygbv");
                waypoints.find(ch).unwrap()
            }
        };
        waypoints.replace_range(..=i, &"X".repeat(i + 1));
        travel_distance += i - prev;
        prev = i;
    }

    travel_distance
}

fn main() {
    let program: Vec<String> = read_file("src/bin/day2/input.txt");

    println!("Day 1");
    println!("\tPart 1: {}", part1(&program[0]));
}

#[test]
fn example_part1() {
    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
}

#[test]
fn input_part1() {
    let program: Vec<String> = read_file("src/bin/day2/input.txt");
    assert_eq!(part1(&program[0]), 3400);
}
