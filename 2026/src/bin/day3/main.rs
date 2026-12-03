use y2026::*;

type Row = i64;
type Column = i64;
type Distance = i64;
type Positions = std::collections::HashSet<(Row, Column)>;

fn parse_trees(text: &Text) -> Positions {
    text.iter()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, ch)| ch == '#')
                .map(move |(c, _)| (r as Row, c as Column))
        })
        .collect()
}

fn straight_square_counter(trees: &Positions) -> usize {
    let mut count = 0;

    for &(row, col) in trees {
        let distances_to_trees_in_same_row: Vec<Distance> = trees
            .iter()
            .filter(|&&(r, c)| r == row && c > col)
            .map(|&(_, c)| c - col)
            .collect();
        for d in distances_to_trees_in_same_row {
            if trees.contains(&(row + d, col + d)) && trees.contains(&(row + d, col)) {
                count += 1;
            }
        }
    }

    count
}

fn rotated_square_counter(trees: &Positions) -> usize {
    let mut count = 0;

    for &(row, col) in trees {
        let distances_to_trees_down_right: Vec<(Distance, Distance)> = trees
            .iter()
            .filter(|&&(r, c)| r >= row && c > col)
            .map(|&(r, c)| (r - row, c - col))
            .collect();
        for (dr, dc) in distances_to_trees_down_right {
            if trees.contains(&(row + dr, col + dc))
                && trees.contains(&(row + dr + dc, col + dc - dr))
                && trees.contains(&(row + dc, col - dr))
            {
                count += 1;
            }
        }
    }

    count
}

fn main() {
    let trees = parse_trees(&read_file("src/bin/day3/input.txt"));

    println!("Day 3");
    println!("\tPart 1: {}", straight_square_counter(&trees));
    println!("\tPart 2: {}", rotated_square_counter(&trees));
}

#[cfg(test)]
fn part_1(map: &str) -> usize {
    straight_square_counter(&parse_trees(&read_text(map.to_string())))
}

#[cfg(test)]
fn part_2(map: &str) -> usize {
    rotated_square_counter(&parse_trees(&read_text(map.to_string())))
}

#[test]
fn example1() {
    let map = "\
        #...#\n\
        .....\n\
        .....\n\
        .....\n\
        #...#";
    assert_eq!(part_1(map), 1);
    assert_eq!(part_2(map), 1);
}

#[test]
fn example2() {
    let map = "\
        #...#\n\
        .....\n\
        ..#..\n\
        .....\n\
        #...#";
    assert_eq!(part_1(map), 1);
    assert_eq!(part_2(map), 1);
}

#[test]
fn example3() {
    let map = "\
        .#..#\n\
        .....\n\
        .....\n\
        .#..#\n\
        .....";
    assert_eq!(part_1(map), 1);
    assert_eq!(part_2(map), 1);
}

#[test]
fn example4() {
    let map = "\
        .....\n\
        .....\n\
        .##..\n\
        .##..\n\
        .....";
    assert_eq!(part_1(map), 1);
    assert_eq!(part_2(map), 1);
}

#[test]
fn example5() {
    let map = "\
        #.###\n\
        .##.#\n\
        ##.##\n\
        .#.#.\n\
        .##.#";
    assert_eq!(part_1(map), 1);
    assert_eq!(part_2(map), 5);
}

#[test]
fn example6() {
    let map = "\
        #..#\n\
        .##.\n\
        .##.\n\
        #..#";
    assert_eq!(part_1(map), 2);
    assert_eq!(part_2(map), 2);
}

#[test]
fn example7() {
    let map = "\
        #...#\n\
        .....\n\
        ..#.#\n\
        .....\n\
        #.#.#";
    assert_eq!(part_1(map), 2);
    assert_eq!(part_2(map), 2);
}

#[test]
fn example8() {
    let map = "\
        #...#..\n\
        .......\n\
        ..#...#\n\
        .......\n\
        #...#..\n\
        .......\n\
        ..#...#";
    assert_eq!(part_1(map), 2);
    assert_eq!(part_2(map), 4);
}

#[test]
fn example9() {
    let map = "\
        .##..\n\
        .##.#\n\
        .....\n\
        #.##.\n\
        ..##.";
    assert_eq!(part_1(map), 2);
    assert_eq!(part_2(map), 3);
}

#[test]
fn example10() {
    let map = "\
        #.#.#\n\
        .....\n\
        #.#.#\n\
        .....\n\
        #.#.#";
    assert_eq!(part_1(map), 5);
    assert_eq!(part_2(map), 6);
}

#[test]
fn example11() {
    let map = "\
        #####\n\
        #####\n\
        #####\n\
        #####\n\
        #####";
    assert_eq!(part_1(map), 30);
}

#[test]
fn example12() {
    let map = "\
        .#...\n\
        ....#\n\
        .....\n\
        #....\n\
        ...#.";
    assert_eq!(part_2(map), 1);
}

#[test]
fn example13() {
    let map = "\
        ..#..\n\
        .....\n\
        #...#\n\
        .....\n\
        ..#..";
    assert_eq!(part_2(map), 1);
}

#[test]
fn example14() {
    let map = "\
        ....#..\n\
        .......\n\
        #......\n\
        .......\n\
        ......#\n\
        .......\n\
        ..#....";
    assert_eq!(part_2(map), 1);
}

#[test]
fn example15() {
    let map = "\
        #..#..#\n\
        .......\n\
        .......\n\
        #..#..#\n\
        .......\n\
        .......\n\
        #..#..#";
    assert_eq!(part_2(map), 6);
}

#[test]
fn example16() {
    let map = "\
        ..#....\n\
        ....#..\n\
        .#....#\n\
        ...#...\n\
        #....#.\n\
        ..#....\n\
        ....#..";
    assert_eq!(part_2(map), 6);
}

#[test]
fn example17() {
    let map = "\
        ###\n\
        ###\n\
        ###";
    assert_eq!(part_1(map), 5);
    assert_eq!(part_2(map), 6);
}

#[test]
fn example18() {
    let map = "\
        ####\n\
        ####\n\
        ####\n\
        ####";
    assert_eq!(part_1(map), 14);
    assert_eq!(part_2(map), 20);
}

#[test]
fn example19() {
    let map = "\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######";
    assert_eq!(part_2(map), 196);
}

#[test]
fn input() {
    let trees = parse_trees(&read_file("src/bin/day3/input.txt"));

    assert_eq!(straight_square_counter(&trees), 277);
    assert_eq!(rotated_square_counter(&trees), 1103);
}
