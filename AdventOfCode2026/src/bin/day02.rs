/// Advent of Code 2026, Day 2
/// Copyright 2026 by Alex Utter

use aocfetch;
use itertools::Itertools;
use std::collections::HashSet;

// Map letter commands ("ROYGBV") to a numeric index.
fn letter2cmd(ch: char) -> Option<u64> {
    match ch {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _   => None,
    }
}

fn parse(input: &str) -> Vec<u64> {
    input.chars().filter_map(letter2cmd).collect()
}

// Calculate distance from one position to another.
fn hop(prev: u64, next: u64) -> u64 {
    if prev < next {
        return next - prev;
    } else {
        return (6 + next) - prev;
    }
}

fn distance(path: &Vec<u64>) -> u64 {
    let mut total = 0u64;
    for next in path.iter() {
        total += hop(total % 6, *next);
    }
    return total;
}

// Naively execute the original command sequence.
fn part1(input: &str) -> u64 {
    distance(&parse(input))
}

// Maximum distance after rearranging the sequence.
fn part2(input: &str) -> u64 {
    // Find unique commands; duplicates always yield +6 distance.
    let mut dupes = 0u64;
    let mut unique = HashSet::<u64>::new();
    for next in parse(input).into_iter() {
        if !unique.insert(next) { dupes += 1; }
    }
    // Brute-force search for the best permutation.
    // (Worst case is 6! = 720 paths, which is quite reasonable.)
    let path_len = unique.len();
    let best_path = unique.into_iter()
        .permutations(path_len)
        .map(|p| distance(&p))
        .max().unwrap();
    return best_path + 6 * dupes;
}

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 2).unwrap();

    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
    assert_eq!(part2("rybryb"), 32);
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
