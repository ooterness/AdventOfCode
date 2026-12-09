/// Advent of Code 2026, Day 9
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::collections::HashMap;
use std::collections::VecDeque;

const DEBUG_VERBOSE: bool = false;

type Mask = u8;
const MASK_N  : Mask = 1u8;
const MASK_S  : Mask = 2u8;
const MASK_E  : Mask = 4u8;
const MASK_W  : Mask = 8u8;
const MASK_NS : Mask = MASK_N | MASK_S; // "|" = 2us
const MASK_EW : Mask = MASK_E | MASK_W; // "-" = 3us
const MASK_SE : Mask = MASK_S | MASK_E; // "F" = 5us
const MASK_SW : Mask = MASK_S | MASK_W; // "7" = 7us
const MASK_NE : Mask = MASK_N | MASK_E; // "L" = 11us
const MASK_NW : Mask = MASK_N | MASK_W; // "J" = 13us

fn mask2char(mask: Mask) -> Option<char> {
    match mask {
        MASK_NS => Some('|'),
        MASK_EW => Some('-'),
        MASK_SE => Some('F'),
        MASK_SW => Some('7'),
        MASK_NE => Some('L'),
        MASK_NW => Some('J'),
        _ => None,
    }
}

type RowCol = (i64, i64);

fn rc_n(rc: &RowCol) -> RowCol { (rc.0-1, rc.1) }
fn rc_s(rc: &RowCol) -> RowCol { (rc.0+1, rc.1) }
fn rc_e(rc: &RowCol) -> RowCol { (rc.0, rc.1+1) }
fn rc_w(rc: &RowCol) -> RowCol { (rc.0, rc.1-1) }
fn rc_adj(rc: &RowCol) -> [RowCol;4] {
    [rc_n(rc), rc_s(rc), rc_e(rc), rc_w(rc)]
}

struct Board {
    grid: HashMap<RowCol, char>,    // Letter for each grid cell.
    rows: usize,
    cols: usize,
}

impl Board {
    fn new(input: &str) -> Self {
        // Initial pass to determine overall size.
        let rows = input.trim().lines().count();
        let cols = input.trim().lines()
            .map(|line| line.trim().chars().count()).max().unwrap();
        let mut board = Board {
            grid: HashMap::new(),
            rows: rows,
            cols: cols,
        };
        // Read the input string, noting unknown tiles.
        let mut queue = VecDeque::<RowCol>::new();
        for (r,line) in input.trim().lines().enumerate() {
            for (c,ch) in line.trim().chars().enumerate() {
                let rc: RowCol = (r as i64, c as i64);
                if ch != '#' { board.grid.insert(rc, ch); }
                if ch == '.' { queue.push_back(rc); }
            }
        }
        if DEBUG_VERBOSE { board.print("Before"); }
        // Start filling in unknown tiles as best we can:
        //  * Seed queue with all unknown tiles.
        //  * Inspect adjacent tiles for connection options.
        //  * After filling an unknown, revisit all adjacent tiles.
        while let Some(rc) = queue.pop_front() {
            for mask in [board.can_connect(&rc), board.must_connect(&rc)] {
                if let Some(ch) = mask2char(mask) {
                    board.grid.insert(rc, ch);
                    for next in rc_adj(&rc).into_iter() {
                        if queue.contains(&next) {continue;}
                        if board.is_empty(&next) {queue.push_back(next)};
                    }
                }
            }
        }
        if DEBUG_VERBOSE { board.print("After"); }
        return board;
    }

    fn is_empty(&self, rc:&RowCol) -> bool {
        if let Some(&ch) = self.grid.get(rc) {
            return ch == '.';
        } else {
            return false;
        }
    }

    fn can_connect(&self, rc:&RowCol) -> Mask {(
        match *self.grid.get(&rc_n(rc)).unwrap_or(&'#') {
            '.' | '|' | 'F' | '7' => MASK_N, _ => 0} |
        match *self.grid.get(&rc_s(rc)).unwrap_or(&'#') {
            '.' | '|' | 'L' | 'J' => MASK_S, _ => 0} |
        match *self.grid.get(&rc_e(rc)).unwrap_or(&'#') {
            '.' | '-' | '7' | 'J' => MASK_E, _ => 0} |
        match *self.grid.get(&rc_w(rc)).unwrap_or(&'#') {
            '.' | '-' | 'F' | 'L' => MASK_W, _ => 0}
    )}

    fn must_connect(&self, rc:&RowCol) -> Mask {(
        match *self.grid.get(&rc_n(rc)).unwrap_or(&'#') {
            '|' | 'F' | '7' => MASK_N, _ => 0} |
        match *self.grid.get(&rc_s(rc)).unwrap_or(&'#') {
            '|' | 'L' | 'J' => MASK_S, _ => 0} |
        match *self.grid.get(&rc_e(rc)).unwrap_or(&'#') {
            '-' | '7' | 'J' => MASK_E, _ => 0} |
        match *self.grid.get(&rc_w(rc)).unwrap_or(&'#') {
            '-' | 'F' | 'L' => MASK_W, _ => 0}
    )}

    fn print(&self, label: &str) {
        println!("{}:", label);
        for r in 0..self.rows {
            for c in 0..self.cols {
                let rc = (r as i64, c as i64);
                let ch = self.grid.get(&rc).unwrap_or(&'#');
                print!("{}", ch);
            }
            println!();
        }
    }

    fn score(&self) -> i64 {
        let mut total = 0i64;
        for (rc, ch) in self.grid.iter() {
            let base: i64 = match ch {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _   => 0,
            };
            let mult = 1 + rc.0 + 1000*rc.1;
            total += base * mult;
        }
        return total;
    }
}

fn part1(input: &str) -> i64 {
    Board::new(input).score()
}

fn part2(_input: &str) -> i64 {
    0 //???
}

const EXAMPLE1: &'static str = "\
    ...#..
    ......
    F...F.
    L..7..
    ......
    ...#..";

const EXAMPLE2: &'static str = "\
    F-7
    |#|
    L-J";

const EXAMPLE3: &'static str = "\
    ..........
    .|.F..|...
    ..|....-..
    ...L.F-..J
    L...#...-.
    .....-...|
    ..7#L..|..
    |.........
    ..||..-.-.
    ..........";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 9).unwrap();

    assert_eq!(part1(EXAMPLE1), 290521);
    assert_eq!(part1(EXAMPLE2), 50104);
    assert_eq!(part1(EXAMPLE3), 1853455);

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
