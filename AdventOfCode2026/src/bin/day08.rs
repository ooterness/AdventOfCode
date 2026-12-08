/// Advent of Code 2026, Day 8
/// Copyright 2026 by Alex Utter

use aocfetch;

struct Password {
    seed: Vec<char>,
    start: usize,
    len: usize,
}

impl Password {
    fn new(input: &str) -> Self {
        let tok: Vec<&str> = input.trim().split_whitespace()
            .filter(|s| !s.is_empty()).collect();
        let seed    = tok[1].chars().collect();
        let start   = tok[4].parse::<usize>().unwrap() - 1;
        let len     = tok[7].parse::<usize>().unwrap();
        return Password { seed:seed, start:start, len:len };
    }

    fn get_char(&self, index: usize) -> char {
        if index < self.seed.len() {
            return self.seed[index];
        } else {
            let mut iter = 0usize;
            let mut base = self.seed.len();
            while base + iter < index {
                iter += 1;
                base += iter;
            }
            return self.get_char(2*iter + base - index);
        }
    }

    fn expand(&self, offset :usize) -> String {
        (0..self.len).map(|n| self.get_char(self.start + offset + n)).collect()
    }
}

fn part1(input: &str) -> String {
    Password::new(input).expand(0)
}

fn part2(input: &str) -> String {
    Password::new(input).expand(100000000000000)
}

const EXAMPLE: &'static str = "\
    Seed: abcde
    Password start: 60
    Password length: 8";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 8).unwrap();

    assert_eq!(part1(EXAMPLE), "dceacbed");
    assert_eq!(part2(EXAMPLE), "edebcaac");

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
