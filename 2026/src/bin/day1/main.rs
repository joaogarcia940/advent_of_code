use aoc::read_file::*;
use std::cmp::Reverse;

type ContainerIds = Vec<u64>;

fn parse_text(lines: Text) -> ContainerIds {
    lines
        .iter()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

fn find_n_most_common(mut container_ids: ContainerIds, n: usize) -> ContainerIds {
    container_ids.sort_unstable();
    let mut pairs: Vec<(u64, usize)> = container_ids
        .chunk_by(PartialEq::eq)
        .map(|run| (run[0], run.len()))
        .collect();
    pairs.sort_by_key(|&(id, count)| (Reverse(count), id));
    pairs.into_iter().take(n).map(|(id, _count)| id).collect()
}

fn main() {
    let container_ids = parse_text(read_lines("src/bin/day1/input.txt"));
    let most_common_container_ids = find_n_most_common(container_ids, 3);

    println!("Day 1");
    println!(
        "\tPart 1: {}",
        most_common_container_ids.iter().product::<u64>()
    );
}

#[test]
fn example() {
    let container_ids = parse_text(read_lines("src/bin/day1/example.txt"));
    assert_eq!(
        find_n_most_common(container_ids, 3).iter().product::<u64>(),
        186276
    );
}

#[test]
fn part1() {
    let container_ids = parse_text(read_lines("src/bin/day1/input.txt"));
    assert_eq!(
        find_n_most_common(container_ids, 3).iter().product::<u64>(),
        206750750
    );
}
