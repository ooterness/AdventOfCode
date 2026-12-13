/// Advent of Code 2026, Day 9
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::LinkedList;
use std::collections::VecDeque;

// Configuration options for speed and diagnostics.
const DEBUG_VERBOSE: usize = 0;     // Verbosity level 0/1/2
const MODE_BREADTH:  bool = false;  // Breadth-first or depth-first?
const MODE_ONE_SEG:  bool = true;   // Iterate one loose end or all?
const SOLVE_PREFILL: bool = true;   // Auto-fill after each step?

// Bit-mask representing possible connections from a given tile.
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

// Convert connection-mask to/from the corresponding ASCII-art symbol.
fn char2mask(tile: char) -> Mask {
    match tile {
        '|' => MASK_NS,
        '-' => MASK_EW,
        'F' => MASK_SE,
        '7' => MASK_SW,
        'L' => MASK_NE,
        'J' => MASK_NW,
        _ => 0,
    }
}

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

// A row and column coordinate.
type RowCol = (i64, i64);

// Move north, south, east, or west from the given coordinate.
fn rc_n(rc: &RowCol) -> RowCol { (rc.0-1, rc.1) }
fn rc_s(rc: &RowCol) -> RowCol { (rc.0+1, rc.1) }
fn rc_e(rc: &RowCol) -> RowCol { (rc.0, rc.1+1) }
fn rc_w(rc: &RowCol) -> RowCol { (rc.0, rc.1-1) }
fn rc_adj(rc: &RowCol) -> [RowCol;4] {
    [rc_n(rc), rc_s(rc), rc_e(rc), rc_w(rc)]
}

// Given a tile with a wire, return the connecting coordinates.
fn tile_adj(rc: &RowCol, ch: char) -> [RowCol;2] {
    match ch {
        '|' => [rc_n(rc), rc_s(rc)],
        '-' => [rc_e(rc), rc_w(rc)],
        'F' => [rc_s(rc), rc_e(rc)],
        '7' => [rc_s(rc), rc_w(rc)],
        'L' => [rc_n(rc), rc_e(rc)],
        'J' => [rc_n(rc), rc_w(rc)],
        _ => panic!("Tile must contain a wire."),
    }
}

// A segment represents a chain of connected tiles.
#[derive(Clone, Debug)]
struct Segment {
    tiles: HashMap<RowCol,char>,    // List of tiles in this segment
    ends: (RowCol, RowCol),         // Coordinate for each end
    next: (RowCol, RowCol),         // Coordinate connecting to each end
}

impl Segment {
    // Create a new segment containing a single tile.
    fn new(rc:RowCol, tile:char) -> Self {
        let adj = tile_adj(&rc, tile);
        Segment {
            tiles: HashMap::from([(rc, tile)]),
            ends: (rc, rc),
            next: (adj[0], adj[1]),
        }
    }

    // Is this segment a loop?
    fn is_loop(&self) -> bool {
        (self.ends.0 == self.next.1) || (self.ends.1 == self.next.0)
    }

    // Could a tile connect to one end of this segment?
    fn adj(&self, rc:RowCol, tile:char) -> bool {
        let adj = tile_adj(&rc, tile);
        return (rc == self.next.0 && adj.contains(&self.ends.0))
            || (rc == self.next.1 && adj.contains(&self.ends.1));
    }

    // If a new tile connects to this segment, add it and return true.
    fn extend(&mut self, rc:RowCol, tile:char) -> bool {
        let adj = tile_adj(&rc, tile);
        if rc == self.next.0 {
            self.next.0 = if adj[0] == self.ends.0 {adj[1]} else {adj[0]};
            self.ends.0 = rc;
        } else if rc == self.next.1 {
            self.next.1 = if adj[0] == self.ends.1 {adj[1]} else {adj[0]};
            self.ends.1 = rc;
        } else { return false; }
        self.tiles.insert(rc, tile);
        return true;
    }

    // If two segments connect, merge them and return true.
    fn merge(&mut self, mut other: Segment) -> bool {
        if self.ends.0 == other.next.0 {
            self.ends.0 = other.ends.1;
            self.next.0 = other.next.1;
        } else if self.ends.0 == other.next.1 {
            self.ends.0 = other.ends.0;
            self.next.0 = other.next.0;
        } else if self.ends.1 == other.next.0 {
            self.ends.1 = other.ends.1;
            self.next.1 = other.next.1;
        } else if self.ends.1 == other.next.1 {
            self.ends.1 = other.ends.0;
            self.next.1 = other.next.0;
        } else {
            return false;
        }
        self.tiles.extend(other.tiles.drain());
        return true;
    }
}

// Complete board state.
#[derive(Debug)]
struct Board {
    grid: HashMap<RowCol, char>,    // Letter for each grid cell
    segs: LinkedList<Segment>,      // Contiguous wire segments
    area: usize,                    // Total available area for wires
    fill: usize,                    // Number of wires currently filled
    rows: usize,                    // Size of the grid boundary
    cols: usize,                    // Size of the grid boundary
    serial: usize,                  // Serial number for strict ordering
}

// Override "clone" to use a global serial-number counter.
// (This allows us to use strict ordering for BinaryHeap.)
static mut BOARD_COUNT: usize = 0usize;
impl Clone for Board {
    fn clone(&self) -> Self {
        let serial = unsafe { BOARD_COUNT += 1; BOARD_COUNT };
        Board {
            grid: self.grid.clone(),
            segs: self.segs.clone(),
            area: self.area.clone(),
            fill: self.fill.clone(),
            rows: self.rows.clone(),
            cols: self.cols.clone(),
            serial: serial,
        }
    }
}

impl PartialOrd for Board {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Board {
    fn eq(&self, other: &Self) -> bool {
        self.serial == other.serial
    }
}

impl Eq for Board {}

impl Ord for Board {
    fn cmp(&self, other: &Self) -> Ordering {
        // For breadth first search only, set priority:
        // (Note: BinaryHeap is a max-heap by default.)
        other.segs.len().cmp(&self.segs.len())      // Lower is better
            .then(self.fill.cmp(&other.fill))       // Higher is better
            .then(self.serial.cmp(&other.serial))   // Don't-care
    }
}

impl Board {
    // Parse input string to create a new board and fill in portions
    // that are already fully constrained (i.e., Part 1).
    fn new(input: &str) -> Self {
        // Initial pass to determine overall size.
        let serial = unsafe { BOARD_COUNT += 1; BOARD_COUNT };
        let rows = input.trim().lines().count();
        let cols = input.trim().lines()
            .map(|line| line.trim().chars().count()).max().unwrap();
        let mut board = Board {
            grid: HashMap::new(),
            segs: LinkedList::new(),
            area: 0usize,
            fill: 0usize,
            rows: rows,
            cols: cols,
            serial: serial,
        };
        // Read the input string, storing fixed tile values.
        for (r,line) in input.trim().lines().enumerate() {
            for (c,ch) in line.trim().chars().enumerate() {
                let rc: RowCol = (r as i64, c as i64);
                if ch != '#' {
                    board.area += 1;
                    board.fill_tile(rc, ch);
                }
            }
        }
        if DEBUG_VERBOSE > 1 { board.print_grid("Before"); }
        // Start filling in unknown tiles as best we can.
        board.fill_obvious();
        if DEBUG_VERBOSE > 1 { board.print_grid("After"); }
        return board;
    }

    // Check if a given location is empty.
    fn is_empty(&self, rc:&RowCol) -> bool {
        if let Some(&ch) = self.grid.get(rc) {
            return ch == '.';
        } else {
            return false;
        }
    }

    // Count the number of complete loop(s).
    fn count_loops(&self) -> usize {
        self.segs.iter().filter(|seg| seg.is_loop()).count()
    }

    // Identify loose ends for all open segments, with overlap-count.
    fn loose_ends(&self) -> HashMap<RowCol, usize> {
        let mut count = HashMap::new();
        for seg in self.segs.iter() {
            if !seg.is_loop() {
                *count.entry(seg.next.0).or_insert(0) += 1;
                *count.entry(seg.next.1).or_insert(0) += 1;
            }
        }
        return count;
    }

    // Is there a loop that doesn't fill the board? (Unsolveable)
    fn has_small_loop(&self) -> bool {
        let empty = self.area - self.fill;
        let loops = self.count_loops();
        return (loops > 1) || (loops > 0 && empty > 0);
    }

    // Does any partial segment end in a dead-end? (Unsolveable)
    fn has_dead_end(&self) -> bool {
        let ok = self.is_solved() || self.segs.iter()
            .all(|seg| self.is_empty(&seg.next.0)
                    && self.is_empty(&seg.next.1));
        return !ok;
    }

    // Do three or more segments want the same next tile? (Unsolveable)
    fn has_triple_point(&self) -> bool {
        self.loose_ends().values().any(|&ct| ct >= 3)
    }

    // Is this board in a fully-solved state?
    fn is_solved(&self) -> bool {
        (self.area == self.fill) && (self.count_loops() == 1)
    }

    // For a given empty location, check adjacent tiles to determine
    // which directions have formed or could form a connection.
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

    // For a given empty location, check adjacent tiles to determine
    // which directions have already formed a connection.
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

    // Create a single tile, or fill in an empty tile.
    // Non-empty tiles are automatically added to the segment list.
    fn fill_tile(&mut self, rc:RowCol, tile:char) {
        if let Some(prev) = self.grid.insert(rc, tile) {
            assert_eq!(prev, '.', "Tile at ({}, {}) is already filled.", rc.0, rc.1);
        }
        if tile != '.' {
            self.fill += 1;
            let mut iter = self.segs.extract_if(|seg| seg.adj(rc, tile));
            if let Some(mut seg0) = iter.next() {
                // Add the new tile to the first adjacent segment.
                // If there's a second, merge it and discard.
                // There should never be a third.
                assert!(seg0.extend(rc, tile));
                if let Some(seg1) = iter.next() {
                    assert!(seg0.merge(seg1));
                }
                if let Some(_) = iter.next() {
                    panic!("Unexpected three-segment merge.");
                }
                self.segs.push_back(seg0);
            } else {
                // No adjacent segments, create a new one.
                let seg0 = Segment::new(rc, tile);
                self.segs.push_back(seg0);
            }
        }
    }

    // Fill in fully-constrained tiles.
    fn fill_obvious(&mut self) {
        // Check if there's any obvious choices:
        //  * Seed queue with all unknown tiles.
        //  * Inspect adjacent tiles for connection options.
        //  * After filling an unknown, revisit all adjacent tiles.
        let mut queue: VecDeque<RowCol> = self.grid.iter()
            .filter(|(_,ch)| **ch == '.')
            .map(|(rc,_)| *rc).collect();
        while let Some(rc) = queue.pop_front() {
            for mask in [self.can_connect(&rc), self.must_connect(&rc)] {
                if let Some(ch) = mask2char(mask) {
                    for next in rc_adj(&rc).into_iter() {
                        if self.is_empty(&next) && !queue.contains(&next) {
                            queue.push_back(next);
                        }
                    }
                    self.fill_tile(rc, ch); break;
                }
            }
        }
    }

    // Print a summary of the grid state, for diagnostics.
    fn print_headline(&self, label: &str) {
        println!("{}: {} / {} tiles, {} segments",
            label, self.fill, self.area, self.segs.len());
    }

    // Print the grid state, for diagnostics.
    fn print_grid(&self, label: &str) {
        // Identify loose ends for all open segments.
        // All of these loose ends should be open space.
        let next = self.loose_ends();
        assert!(next.keys().all(|&rc| self.grid.get(&rc) == Some(&'.')));
        // Print the ASCII-art grid, substituting '*' for loose ends.
        self.print_headline(label);
        for r in 0..self.rows {
            print!("  ");
            for c in 0..self.cols {
                let rc = (r as i64, c as i64);
                let ch1 = self.grid.get(&rc).cloned().unwrap_or('#');
                let ch2 = if next.contains_key(&rc) {'*'} else {ch1};
                print!("{}", ch2);
            }
            println!();
        }
    }

    // Print the segment state, for diagnostics.
    fn print_segs(&self, label: &str) {
        // Start with a grid showing only the empty spaces.
        let mut grid: HashMap<RowCol, char> = self.grid.iter()
            .map(|(rc, ch)| (*rc, *ch))
            .filter(|(_, ch)| *ch == '.').collect();
        // Pre-processing to identify different segments.
        for (n, seg) in self.segs.iter().enumerate() {
            for &rc in seg.tiles.keys() {
                // Mark each contiguous segment with a number.
                if let Some(ch) = char::from_digit((n % 16) as u32, 16) {
                    assert_eq!(grid.insert(rc, ch), None);
                }
            }
        }
        // Print the modified character grid.
        self.print_headline(label);
        for r in 0..self.rows {
            print!("  ");
            for c in 0..self.cols {
                let rc = (r as i64, c as i64);
                let ch = grid.get(&rc).cloned().unwrap_or('#');
                print!("{}", ch);
            }
            println!();
        }
    }

    // Calculate the repair time using the designated method.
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

    // Suggest next move(s) to continue filling in the board.
    // If MODE_ONE_SEG is set, only consider the head of one Segment.
    // Otherwise, suggest all branches from all open Segments.
    fn suggest(&self) -> Vec<(RowCol,char)> {
        let mut result = Vec::new();
        for seg in self.segs.iter() {
            for rc in [seg.next.0, seg.next.1] {
                assert!(self.is_empty(&rc));
                let mask = self.can_connect(&rc);
                let ext = ['|', '-', 'F', '7', 'L', 'J'].into_iter()
                    .filter(|&ch| char2mask(ch) & !mask == 0)
                    .filter(|&ch| seg.adj(rc, ch))
                    .map(|ch| (rc, ch));
                result.extend(ext);
                if MODE_ONE_SEG { return result; }
            }
        }
        return result;
    }

    // Identify possible next states.
    fn search(&self) -> Vec<Self> {
        let mut queue = Vec::new();
        for (rc, ch) in self.suggest().into_iter() {
            let mut next = self.clone();
            next.fill_tile(rc, ch);
            if DEBUG_VERBOSE > 1 {
                println!("Inserting '{}' at ({}, {})", ch, rc.0, rc.1);
                next.print_grid("Next-Grid");
                next.print_segs("Next-Segs");
            }
            if SOLVE_PREFILL {
                next.fill_obvious();
            }
            if DEBUG_VERBOSE > 0 {
                next.print_headline("Search");
            } else if DEBUG_VERBOSE > 1 {
                next.print_grid("Fill-Segs");
                next.print_segs("Fill-Segs");
            }
            if next.has_small_loop() || next.has_dead_end() || next.has_triple_point() {
                if DEBUG_VERBOSE > 1 {
                    println!("  Unsolvable state:{}{}{}",
                        if next.has_small_loop()    {" Loop"} else {""},
                        if next.has_dead_end()      {" Dead"} else {""},
                        if next.has_triple_point()  {" Trip"} else {""});
                }
            } else {
                queue.push(next);
            }
        }
        return queue;
    }

    // Attempt to find a solution that fills the entire board.
    fn solve(&self) -> Option<Self> {
        if self.is_solved() {
            // Special case for already-solved inputs.
            return Some(self.clone());
        } else if MODE_BREADTH {
            // Breadth-first search, prioritized by remaining empty space.
            let mut queue = BinaryHeap::from([self.clone()]);
            while let Some(state) = queue.pop() {
                for next in state.search().into_iter() {
                    if next.is_solved() {
                        if DEBUG_VERBOSE > 0 { next.print_grid("Final"); }
                        return Some(next);      // Solution found!
                    } else {
                        queue.push(next);       // Continue searching
                    }
                }
            }
        } else {
            // Depth-first search using recursion.
            for next in self.search().into_iter() {
                if let Some(soln) = next.solve() {
                    if DEBUG_VERBOSE > 0 { next.print_grid("Final"); }
                    return Some(soln);          // Solution found!
                }
            }
        }
        // No solution on this branch.
        return None;
    }
}

fn part1(input: &str) -> i64 {
    Board::new(input).score()
}

fn part2(input: &str) -> i64 {
    Board::new(input).solve().unwrap().score()
}

const EXAMPLE1: &'static str = "\
    F-7
    |#|
    L-J";

const EXAMPLE2: &'static str = "\
    ...#..
    ......
    F...F.
    L..7..
    ......
    ...#..";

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

    assert_eq!(part1(EXAMPLE1), 50104);
    assert_eq!(part1(EXAMPLE2), 290521);
    assert_eq!(part1(EXAMPLE3), 1853455);
    assert_eq!(part2(EXAMPLE1), 50104);
    assert_eq!(part2(EXAMPLE2), 662985);
    assert_eq!(part2(EXAMPLE3), 2663193);

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
