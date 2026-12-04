/// Advent of Code 2026, Day 4
/// Copyright 2026 by Alex Utter

use aocfetch;

// Convert a character to a bit-mask of matching color-codes.
type Mask = u8;
fn char2mask(ch: char) -> Option<Mask> {
    match ch {
        'r' => Some(0x01),
        'o' => Some(0x02),
        'y' => Some(0x04),
        'g' => Some(0x08),
        'b' => Some(0x10),
        'v' => Some(0x20),
        '?' => Some(0x3F),
        _   => None,
    }
}

struct Barcode {
    masks: Vec<Mask>,
}

impl Barcode {
    // Parse a barcode string.
    fn new(line: &str) -> Self {
        Barcode {
            masks: line.trim().chars().filter_map(char2mask).collect(),
        }
    }

    // Considering the first barcode modulo len, find all legal options
    // that could describe the longer barcode including wildcards.
    fn fold(&self, len: usize) -> Self {
        assert!(0 < len && len <= self.masks.len());
        let mut result = Barcode { masks: vec![Mask::MAX; len] };
        for (n, mask) in self.masks.iter().enumerate() {
            result.masks[n % len] &= mask;
        }
        return result;
    }

    // Test if a barcode has at least one valid option in each slot.
    fn valid(&self) -> bool {
        self.masks.iter().all(|&m| m > 0)
    }

    // Find the length of the shortest program matching this barcode.
    fn shortest_program(&self) -> usize {
        for n in 1..self.masks.len() {
            if self.fold(n).valid() { return n; }
        }
        return self.masks.len();
    }
}

fn part1(input: &str) -> usize {
    input.trim().lines()
        .map(|line| Barcode::new(line).shortest_program())
        .sum()
}

fn part2(input: &str) -> usize {
    Barcode::new(input).shortest_program()
}

const EXAMPLE1: &'static str = "\
    rgbrgbrgbr
    ?rv
    o??v???y
    ??bg?v??
    ??b?????
    ???";

const EXAMPLE2: &'static str = "\
    rro??
    ?g
    ?g???
    ??r?????
    ??g?
    ??
    yy?v?o
    ???v
    b?g??
    ?y??v?or
    ????r?o
    ??
    ?????
    ?r??v?r";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 4).unwrap();

    assert_eq!(part1(EXAMPLE1), 16);
    assert_eq!(part2(EXAMPLE2), 16);

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
