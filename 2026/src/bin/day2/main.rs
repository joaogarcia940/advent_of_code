use y2026::*;

const SEQUENCE: &str = "roygbv";

fn run(program: &str) -> usize {
    let mut waypoints = String::new();
    let mut prev: usize = 0;
    let mut travel_distance: usize = 0;

    for ch in std::iter::once('r').chain(program.chars()) {
        let i = match waypoints.find(ch) {
            Some(i) => i,
            None => {
                waypoints.push_str(SEQUENCE);
                waypoints.find(ch).unwrap()
            }
        };
        waypoints.replace_range(..=i, &"X".repeat(i + 1));
        travel_distance += i - prev;
        prev = i;
    }

    travel_distance
}

fn rearrange(original: &str) -> String {
    let mut program: Vec<char> = std::iter::once('r').chain(original.chars()).collect();

    program.sort_by_key(|&ch| (ch != 'r', std::cmp::Reverse(SEQUENCE.find(ch).unwrap())));

    program.into_iter().skip(1).collect()
}

fn main() {
    let program: Vec<String> = read_file("src/bin/day2/input.txt");

    println!("Day 2");
    println!("\tPart 1: {}", run(&program[0]));
    println!("\tPart 2: {}", run(&rearrange(&program[0])));
}

#[test]
fn example_part1() {
    assert_eq!(run("obbvb"), 16);
    assert_eq!(run("roygbv"), 11);
    assert_eq!(run("vbgyor"), 30);
    assert_eq!(run("vvvvvv"), 35);
}

#[test]
fn input_part1() {
    let program: Vec<String> = read_file("src/bin/day2/input.txt");
    assert_eq!(run(&program[0]), 3400);
}

#[test]
fn example_part2() {
    let rearrange_example1 = rearrange("rybryb");
    assert_eq!(rearrange_example1, "rrbbyy");
    assert_eq!(run(&rearrange(&rearrange_example1)), 32);

    let rearrange_example2 = rearrange("vrvbvg");
    assert_eq!(rearrange_example2, "rvvvbg");
    assert_eq!(run(&rearrange(&rearrange_example2)), 33);

    assert_eq!(run(&rearrange("groovyyoyo")), 55);

    assert_eq!(run(&rearrange("roygbvroygbvroygbv")), 103);
}

#[test]
fn input_part2() {
    let program: Vec<String> = read_file("src/bin/day2/input.txt");
    let _a = rearrange(&program[0]);
    assert_eq!(run(&rearrange(&program[0])), 5599);
}
