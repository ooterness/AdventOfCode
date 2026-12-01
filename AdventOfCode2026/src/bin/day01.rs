/// Advent of Code 2026, Day 1
/// Copyright 2026 by Alex Utter

use aocfetch;

use std::collections::HashMap;

struct Inventory {
    count: HashMap<u64, u64>,
}

impl Inventory {
    fn new(input: &str) -> Self {
        let mut items = Inventory { count: HashMap::new() };
        for line in input.trim().split_whitespace() {
            if let Some(x) = line.trim().parse::<u64>().ok() {
                *items.count.entry(x).or_insert(0) += 1;
            }
        }
        return items;
    }

    // Return a vector of (count, id) pairs, sorted by ascending count.
    fn sort_by_count(&self) -> Vec<(u64, u64)> {
        let mut items: Vec<(u64, u64)> = self.count.iter().map(|(x,y)| (*y,*x)).collect();
        items.sort();
        return items;
    }

    fn part1(&self) -> u64 {
        self.sort_by_count().iter().rev().take(3)
            .map(|(_ct,id)| id).product::<u64>()
    }

    fn part2(&self) -> u64 {
        self.sort_by_count().iter().take(3)
            .map(|(_ct,id)| id).product::<u64>()
    }
}

const EXAMPLE: &'static str =
    "57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 1).unwrap();
    let example = Inventory::new(EXAMPLE);

    assert_eq!(example.part1(), 186276);
    assert_eq!(example.part2(), 193050);

    let time = std::time::Instant::now();
    let data = Inventory::new(&input);
    println!("Part 1: {}", data.part1());
    println!("Part 2: {}", data.part2());
    println!("Elapsed time: {:.1?}", time.elapsed());
}
