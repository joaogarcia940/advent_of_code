use y2026::read_file::*;

type ContainerIds = Vec<u64>;

fn parse_text(lines: Text) -> ContainerIds {
    lines
        .iter()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

fn sort_by_frequency(mut container_ids: ContainerIds) -> ContainerIds {
    container_ids.sort_unstable();
    let mut pairs: Vec<(u64, usize)> = container_ids
        .chunk_by(PartialEq::eq)
        .map(|run| (run[0], run.len()))
        .collect();
    pairs.sort_by_key(|&(id, count)| (count, id));
    pairs.into_iter().map(|(id, _count)| id).collect()
}

fn solver(container_ids: ContainerIds) -> (ContainerIds, ContainerIds) {
    let sorted_container_ids = sort_by_frequency(container_ids);
    let most_common_container_ids = &sorted_container_ids[&sorted_container_ids.len() - 3..];
    let least_common_container_ids = &sorted_container_ids[..3];
    (
        most_common_container_ids.to_vec(),
        least_common_container_ids.to_vec(),
    )
}

fn main() {
    let container_ids = parse_text(read_lines("src/bin/day1/input.txt"));
    let (most_common_container_ids, least_common_container_ids) = solver(container_ids);

    println!("Day 1");
    println!(
        "\tPart 1: {}",
        most_common_container_ids.iter().product::<u64>()
    );
    println!(
        "\tPart 2: {}",
        least_common_container_ids.iter().product::<u64>()
    );
}

#[test]
fn example() {
    let container_ids = parse_text(read_lines("src/bin/day1/example.txt"));
    let (most, least) = solver(container_ids);

    assert_eq!(
        (most.iter().product::<u64>(), least.iter().product::<u64>()),
        (186276, 193050)
    );
}

#[test]
fn input() {
    let container_ids = parse_text(read_lines("src/bin/day1/input.txt"));
    let (most, least) = solver(container_ids);

    assert_eq!(
        (most.iter().product::<u64>(), least.iter().product::<u64>()),
        (206750750, 25145320)
    );
}
