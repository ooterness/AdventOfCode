/// Advent of Code 2026, Day 3
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::collections::HashSet;

type RowCol = (i64, i64);

struct Grid {
    trees: HashSet<RowCol>,
    rmax: i64,
    cmax: i64,
}

impl Grid {
    fn new(input: &str) -> Self {
        let mut grid = Self { trees: HashSet::new(), rmax:0, cmax:0 };
        for (r, row) in input.trim().lines().enumerate() {
            for (c, col) in row.trim().chars().enumerate() {
                if col == '#' {
                    grid.trees.insert((r as i64, c as i64));
                    grid.rmax = std::cmp::max(grid.rmax, r as i64);
                    grid.cmax = std::cmp::max(grid.cmax, c as i64);
                }
            }
        }
        return grid;
    }
}

// Count grid-aligned squares.
fn part1(input: &str) -> usize {
    let grid = Grid::new(input);
    let mut count = 0usize;
    for &(r, c) in grid.trees.iter() {
        let smax = std::cmp::min(grid.rmax - r, grid.cmax - c);
        for s in 1..=smax {
            if grid.trees.contains(&(r, c+s))
            && grid.trees.contains(&(r+s, c))
            && grid.trees.contains(&(r+s, c+s)) {
                count += 1;
            }
        }
    }
    return count;
}

// Count squares of any rotation.
fn part2(input: &str) -> usize {
    let grid = Grid::new(input);
    let mut count = 0usize;
    for &(r1, c1) in grid.trees.iter() {
        for &(r2, c2) in grid.trees.iter() {
            let dr = r2 - r1;
            let dc = c2 - c1;
            if r2 > r1 && c2 >= c1
            && grid.trees.contains(&(r2, c2))
            && grid.trees.contains(&(r1-dc, c1+dr))
            && grid.trees.contains(&(r2-dc, c2+dr)) {
                count += 1;
            }
        }
    }
    return count;
}

const EXAMPLE1: &'static str = "\
    #..#
    .##.
    .##.
    #..#";

const EXAMPLE2: &'static str = "\
    #...#
    .....
    ..#.#
    .....
    #.#.#";

const EXAMPLE3: &'static str = "\
    #...#..
    .......
    ..#...#
    .......
    #...#..
    .......
    ..#...#";

const EXAMPLE4: &'static str = "\
    .##..
    .##.#
    .....
    #.##.
    ..##.";

const EXAMPLE5: &'static str = "\
    #.#.#
    .....
    #.#.#
    .....
    #.#.#";

const EXAMPLE6: &'static str = "\
    #####
    #####
    #####
    #####
    #####";

const EXAMPLE7: &'static str = "\
    ..#....
    ....#..
    .#....#
    ...#...
    #....#.
    ..#....
    ....#..";

const EXAMPLE8: &'static str = "\
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#";

const EXAMPLE9: &'static str = "\
    #######
    #######
    #######
    #######
    #######
    #######
    #######";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 3).unwrap();

    assert_eq!(part1(EXAMPLE1), 2);
    assert_eq!(part1(EXAMPLE2), 2);
    assert_eq!(part1(EXAMPLE3), 2);
    assert_eq!(part1(EXAMPLE4), 2);
    assert_eq!(part1(EXAMPLE5), 5);
    assert_eq!(part1(EXAMPLE6), 30);
    assert_eq!(part2(EXAMPLE5), 6);
    assert_eq!(part2(EXAMPLE7), 6);
    assert_eq!(part2(EXAMPLE8), 5);
    assert_eq!(part2(EXAMPLE9), 196);

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
