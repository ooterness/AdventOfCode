/// Advent of Code 2026, Day 9
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::collections::HashSet;

// Diagnostic verbosity level (0/1/2)
const DEBUG_VERBOSE: usize = 0;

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
const MASK_ANY : Mask = MASK_N | MASK_S | MASK_E | MASK_W;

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

// Paired location and direction.
type Step = (RowCol, Mask);
fn step_next(step:Step) -> Step {
    match step.1 {
        MASK_N => (rc_n(&step.0), step.1),
        MASK_S => (rc_s(&step.0), step.1),
        MASK_E => (rc_e(&step.0), step.1),
        _      => (rc_w(&step.0), step.1),
    }
}

// Complete board state.
#[derive(Clone)]
struct Board {
    grid: Vec<char>,        // Letter for each grid cell
    empty: HashSet<RowCol>, // List of empty tiles
    area: usize,            // Number of filled tiles for solution
    fill: usize,            // Number of non-empty tiles
    rows: usize,            // Size of the grid boundary
    cols: usize,            // Size of the grid boundary
}

impl Board {
    // Parse input string to create a new board and fill in portions
    // that are already fully constrained (i.e., Part 1).
    fn new(input: &str) -> Self {
        // Initial pass to determine overall size.
        let rows = input.trim().lines().count();
        let cols = input.trim().lines()
            .map(|line| line.trim().chars().count()).max().unwrap();
        let mut board = Board {
            grid: vec!['.';rows*cols],
            empty: HashSet::new(),
            area: 0usize,
            fill: 0usize,
            rows: rows,
            cols: cols,
        };
        // Read the input string, storing fixed tile values.
        for (r,line) in input.trim().lines().enumerate() {
            for (c,ch) in line.trim().chars().enumerate() {
                let rc = (r as i64, c as i64);
                if ch == '.' { board.empty.insert(rc); }
                else         { board.fill += 1; }
                if ch != '#' { board.area += 1; }
                board.grid[cols*r+c] = ch;
            }
        }
        if DEBUG_VERBOSE > 1 { board.print_grid("Before"); }
        // Start filling in unknown tiles as best we can.
        let changed = board.fill_obvious();
        if DEBUG_VERBOSE > 1 { board.print_grid("After"); }
        assert!(board.validate(&changed));
        return board;
    }

    // Convert row and column to array-index, or vice-versa.
    fn rc2idx(&self, rc:&RowCol) -> Option<usize> {
        if 0 <= rc.0 && rc.0 < self.rows as i64
        && 0 <= rc.1 && rc.1 < self.cols as i64 {
            Some(self.cols * (rc.0 as usize) + (rc.1 as usize))
        } else {
            None
        }
    }

    // Get the tile at a given location.
    fn get_tile(&self, rc:&RowCol) -> char {
        if let Some(idx) = self.rc2idx(rc) {self.grid[idx]} else {'#'}
    }

    // Set the tile at a given location.
    fn set_tile(&mut self, rc:&RowCol, ch:char) {
        if let Some(idx) = self.rc2idx(rc) {
            assert_eq!(self.grid[idx], '.', "Tile already filled.");
            assert_ne!(ch, '.', "Cannot set filled tile to empty.");
            self.grid[idx] = ch;
            self.fill += 1;
            self.empty.remove(rc);
        } else {
            panic!("Out of bounds.");
        }
    }

    // Is the designated location empty?
    fn is_empty(&self, rc: &RowCol) -> bool {
        self.get_tile(rc) == '.'
    }

    // Is this board in a fully-solved state?
    fn is_solved(&self) -> bool {
        self.empty.is_empty()
    }

    // For a given location, check adjacent tiles to determine
    // which directions have formed or could form a connection.
    fn can_connect(&self, rc:&RowCol) -> Mask {(
        match self.get_tile(&rc_n(rc)) {
            '.' | '|' | 'F' | '7' => MASK_N, _ => 0} |
        match self.get_tile(&rc_s(rc)) {
            '.' | '|' | 'L' | 'J' => MASK_S, _ => 0} |
        match self.get_tile(&rc_e(rc)) {
            '.' | '-' | '7' | 'J' => MASK_E, _ => 0} |
        match self.get_tile(&rc_w(rc)) {
            '.' | '-' | 'F' | 'L' => MASK_W, _ => 0}
    )}

    // For a given location, check adjacent tiles to determine
    // which directions have already formed a connection.
    fn must_connect(&self, rc:&RowCol) -> Mask {(
        match self.get_tile(&rc_n(rc)) {
            '|' | 'F' | '7' => MASK_N, _ => 0} |
        match self.get_tile(&rc_s(rc)) {
            '|' | 'L' | 'J' => MASK_S, _ => 0} |
        match self.get_tile(&rc_e(rc)) {
            '-' | '7' | 'J' => MASK_E, _ => 0} |
        match self.get_tile(&rc_w(rc)) {
            '-' | 'F' | 'L' => MASK_W, _ => 0}
    )}

    // For a given location, determine which directions are connected.
    fn is_connected(&self, rc:&RowCol) -> Mask {
        char2mask(self.get_tile(rc))
    }

    // Fill in tiles that can be constrained by immediate neighbors.
    // Return a list of changed tile locations.
    fn fill_obvious(&mut self) -> HashSet<RowCol> {
        // Seed working queue with all empty tiles, inspect each one,
        // then revisit empty tiles adjacent to any changes.
        let mut changed = HashSet::new();
        let mut queue = self.empty.clone();
        while let Some(rc) = queue.iter().next().cloned() {
            queue.remove(&rc);  // No built-in "pop" method.
            let tile = mask2char(self.can_connect(&rc))
                   .or(mask2char(self.must_connect(&rc)));
            if let Some(ch) = tile {
                for next in rc_adj(&rc).into_iter() {
                    if self.is_empty(&next) && !queue.contains(&next) {
                        queue.insert(next);
                    }
                }
                self.set_tile(&rc, ch);
                changed.insert(rc);
            }
        }
        return changed;
    }

    // Print a summary of the grid state, for diagnostics.
    fn print_headline(&self, label: &str) {
        println!("{}: {} / {} tiles", label, self.fill, self.area);
    }

    // Print the grid state, for diagnostics.
    fn print_grid(&self, label: &str) {
        self.print_headline(label);
        for r in 0..self.rows {
            print!("  ");
            for c in 0..self.cols {
                print!("{}", self.grid[self.cols*r + c]);
            }
            println!();
        }
    }

    // Calculate the repair time using the designated method.
    fn score(&self) -> usize {
        let mut total = 0usize;
        for r in 0..self.rows {
            for c in 0..self.cols {
                let ch = self.grid[self.cols*r + c];
                let base: usize = match ch {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _   => 0,
                };
                total += base * (1 + r + 1000*c);
            }
        }
        return total;
    }

    // Helper function for walk_path(...).
    fn walk_next(&self, step:Step) -> Step {
        let ch = self.get_tile(&step.0);
        let dir = match (ch, step.1) {
            ('|', MASK_N) => MASK_N,
            ('|', _     ) => MASK_S,
            ('-', MASK_E) => MASK_E,
            ('-', _     ) => MASK_W,
            ('F', MASK_N) => MASK_E,
            ('F', _     ) => MASK_S,
            ('7', MASK_N) => MASK_W,
            ('7', _     ) => MASK_S,
            ('L', MASK_S) => MASK_E,
            ('L', _     ) => MASK_N,
            ('J', MASK_S) => MASK_W,
            ('J', _     ) => MASK_N,
            _  => panic!("Unexpected tile in path."),
        };
        return step_next((step.0, dir));
    }

    // Walk a path until the end. If it forms a loop, return the size.
    fn walk_path(&self, start:&RowCol, visited:&mut HashSet<RowCol>) -> Option<usize> {
        let mut step = (*start, MASK_ANY);
        let mut count = 0usize;
        while !self.is_empty(&step.0) && !visited.contains(&step.0) {
            count += 1;
            visited.insert(step.0);
            step = self.walk_next(step);
            if step.0 == *start { return Some(count); }
        }
        return None;
    }

    // Given a list of recent changes, check for unwinnable conditions.
    fn validate(&self, changed:&HashSet<RowCol>) -> bool {
        // Check for mismatched dead-end connections.
        for rc in changed.iter() {
            let mask = self.must_connect(rc) & !self.is_connected(rc);
            if mask > 0 { return false; }
        }
        // Check for impossible three-way and four-way connections.
        for rc in changed.iter() {
            for adj in rc_adj(rc) {
                let mask = self.must_connect(&adj);
                if mask.count_ones() > 2 { return false; }
            }
        }
        // Check for isolated loops.
        // (Keep a cumulative list to avoid duplicate effort.)
        let mut visited = HashSet::new();
        for rc in changed.iter() {
            if let Some(len) = self.walk_path(rc, &mut visited) {
                if DEBUG_VERBOSE > 1 {
                    println!("  Loop detected, length = {}", len);
                }
                if len < self.area { return false; }
            }
        }
        // All inspections passed.
        return true;
    }

    // Apply a change and validate the result.
    fn apply(&self, rc:RowCol, ch:char) -> Option<Self> {
        let mut next = self.clone();
        let mut changed = HashSet::from([rc]);
        next.set_tile(&rc, ch);
        if DEBUG_VERBOSE > 1 {
            println!("Inserting '{}' at ({}, {})", ch, rc.0, rc.1);
            next.print_grid("Next-Grid");
        }
        changed.extend(next.fill_obvious());
        if DEBUG_VERBOSE > 0 {
            next.print_headline("Search");
        } else if DEBUG_VERBOSE > 1 {
            next.print_grid("Fill-Segs");
        }
        if next.validate(&changed) { Some(next) } else { None }
    }

    // Suggest move pairs to continue filling in the board.
    fn suggest(&self) -> Vec<(RowCol,char,char)> {
        let mut accum = Vec::new();
        for &rc in self.empty.iter() {
            let mask1 = !self.can_connect(&rc);
            let mask2 = self.must_connect(&rc);
            let cvec: Vec<_> = ['|', '-', 'F', '7', 'L', 'J'].into_iter()
                .filter(|&ch| char2mask(ch) & mask1 == 0)
                .filter(|&ch| char2mask(ch) & mask2 == mask2)
                .collect();
            if cvec.len() == 2 { accum.push((rc, cvec[0], cvec[1])); }
        }
        assert!(!accum.is_empty(), "No valid suggestions.");
        return accum;
    }

    // Targeted search of paired branches, applying many potential
    // changes to promote early pruning of the search tree.
    fn search(&self) -> Vec<Self> {
        let mut state = self.clone();
        for pass in 0..2 {
            for (rc, ch1, ch2) in self.suggest().into_iter() {
                // Skip this suggestion if it's already OBE.
                if !state.is_empty(&rc) { continue; }
                // Try both halves of the branch...
                let next1 = state.apply(rc, ch1);
                let next2 = state.apply(rc, ch2);
                match (pass, next1, next2) {
                    // If both fail, this entire sub-tree is a dead end.
                    (_, None, None) => return Vec::new(),
                    // If only one succeeds, apply that change immediately.
                    (_, Some(x), None) => state = x,
                    (_, None, Some(y)) => state = y,
                    // If both succeed, we need to branch.  Ignore this
                    // outcome on the first pass for early pruning. On
                    // subsequent passes, immediately return both branches.
                    (0, Some(_), Some(_)) => {},
                    (_, Some(x), Some(y)) => return vec![x,y],
                }
            }
        }
        // If the second pass didn't find a branch, return the current state.
        return vec![state];
    }

    // Attempt to find a solution that fills the entire board.
    fn solve(&self) -> Option<Self> {
        if self.is_solved() {
            // Special case for already-solved inputs.
            return Some(self.clone());
        } else {
            // Depth-first search using recursion.
            for next in self.search().into_iter() {
                if let Some(soln) = next.solve() {
                    if DEBUG_VERBOSE > 1 { next.print_grid("Final"); }
                    return Some(soln);
                }
            }
        }
        // No solution on this branch.
        return None;
    }
}

fn part1(input: &str) -> usize {
    Board::new(input).score()
}

fn part2(input: &str) -> usize {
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
