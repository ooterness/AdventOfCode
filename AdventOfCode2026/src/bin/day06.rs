/// Advent of Code 2026, Day 6
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::collections::HashMap;
use std::collections::HashSet;

const DEBUG_VERBOSE: bool = false;

type Chain = (usize, usize);
type RowCol = (i64, i64);
type GridFwd = HashMap<RowCol, usize>;
type GridInv = HashMap<usize, RowCol>;

struct Node {
    id: usize,
    adj: HashSet<usize>,
}

impl Node {
    fn new(id: usize) -> Self {
        Node { id:id, adj:HashSet::new() }
    }
}

struct Grid {
    node: HashMap<usize, Node>,
    size: i64,
}

impl Grid {
    // Parse a problem description into a complete list of connections.
    fn new(input: &str) -> Self {
        // Parse each line of the input...
        let mut grid = Grid { node:HashMap::new(), size:0 };
        for line in input.trim().lines() {
            // Tokenize the line, e.g., "5-7,6,2" -> 5, 7, 6, 2.
            let tok: Vec<usize> = line.trim().split(&['-', ','])
                .filter_map(|s| s.parse::<usize>().ok())
                .collect();
            // Create each A-B and B-A crosslink.
            for n in 1..tok.len() {
                grid.get_mut(tok[0]).adj.insert(tok[n]);
                grid.get_mut(tok[n]).adj.insert(tok[0]);
            }
        }
        // Use node-count to determine size.  (Should be a perfect square.)
        let node_count = grid.node.len() as i64;
        while grid.size*grid.size < node_count { grid.size += 1; }
        assert_eq!(grid.size*grid.size, node_count);
        return grid;
    }

    // Get a mutable reference to the given node by ID.
    // If an entry doesn't already exist for this ID, create it.
    fn get_mut(&mut self, id: usize) -> &mut Node {
        self.node.entry(id).or_insert(Node::new(id))
    }

    // Given two corner/edge pieces, find the next in the chain.
    fn next_edge(&self, id_prev: usize, id_curr: usize) -> Chain {
        for &id_next in self.node[&id_curr].adj.iter() {
            if id_next != id_prev && self.node[&id_next].adj.len() < 4 {
                return (id_curr, id_next);
            }
        }
        panic!("Can't find matching node.")
    }

    // Given three adjacent pieces, find the next middle piece.
    fn next_mid(&self, ul: usize, ur: usize, ll: usize) -> usize {
        let adj1 = &self.node[&ur].adj;
        let adj2 = &self.node[&ll].adj;
        for &lr in adj1.iter() {
            if lr != ul && adj2.contains(&lr) { return lr; }
        }
        panic!("Can't find matching node.")
    }

    // Return the row/column position at the middle of the square grid.
    fn mid(&self) -> RowCol {
        let tmp = (self.size - 1) / 2;
        return (tmp, tmp);
    }

    // Solve the complete row/column grid of all nodes.
    // Return value maps row/column coordinate to a node ID.
    fn solve(&self) -> GridFwd {
        // First step is to find the four corner nodes.
        let corners: Vec<&Node> = self.node.values()
            .filter(|node| node.adj.len() == 2).collect();
        assert_eq!(corners.len(), 4);
        // Arbitrarily choose one corner to start the top and left edges.
        // (This choice rotates or mirrors the unique solution.)
        let mut posn = HashMap::new();
        let mut tmp_iter = corners[0].adj.iter();
        let mut next0: Chain = (corners[0].id, *tmp_iter.next().unwrap());
        let mut next1: Chain = (corners[0].id, *tmp_iter.next().unwrap());
        posn.insert((0, 0), corners[0].id);
        for n in 1..self.size {
            posn.insert((0, n), next0.1);
            posn.insert((n, 0), next1.1);
            next0 = self.next_edge(next0.0, next0.1);
            next1 = self.next_edge(next1.0, next1.1);
        }
        // Continue building the bottom and right edges.
        for n in 1..self.size {
            posn.insert((n, self.size-1), next0.1);
            posn.insert((self.size-1, n), next1.1);
            next0 = self.next_edge(next0.0, next0.1);
            next1 = self.next_edge(next1.0, next1.1);
        }
        // Fill in the middle, one row at a time.
        for r in 1..self.size-1 {
            for c in 1..self.size-1 {
                let ul = posn[&(r-1, c-1)];
                let ur = posn[&(r-1, c)];
                let ll = posn[&(r, c-1)];
                posn.insert((r, c), self.next_mid(ul, ur, ll));
            }
        }
        if DEBUG_VERBOSE {
            println!("Solved grid, size = {}", self.size);
            for r in 0..self.size {
                for c in 0..self.size {
                    if let Some(id) = posn.get(&(r,c)) {
                        print!("{:04}, ", id)
                    } else {
                        print!("????, ");
                    }
                }
                println!();
            }
        }
        return posn;
    }
}

// Choose one of eight possible Cartesian orientations.
fn orient(rc: RowCol, d: RowCol, n: usize) -> RowCol {
    match n {
        0 => ( rc.0 - d.0,  rc.1 - d.1),
        1 => (-rc.0 - d.0,  rc.1 - d.1),
        2 => ( rc.0 - d.0, -rc.1 - d.1),
        3 => (-rc.0 - d.0, -rc.1 - d.1),
        4 => ( rc.1 - d.0,  rc.0 - d.1),
        5 => (-rc.1 - d.0,  rc.0 - d.1),
        6 => ( rc.1 - d.0, -rc.0 - d.1),
        _ => (-rc.1 - d.0, -rc.0 - d.1),
    }
}

fn part1(input: &str) -> usize {
    // Solve the grid, mapping row/column to node ID.
    let grid = Grid::new(input);
    let posn: GridFwd = grid.solve();
    // Return node ID at the middle of the grid.
    return posn[&grid.mid()];
}

fn part2(input: &str) -> RowCol {
    // Solve the grid, mapping node ID to row/column.
    let grid = Grid::new(input);
    let posn: GridInv = grid.solve().into_iter()
        .map(|(rc,id)| (id,rc)).collect();
    // Calculate unoriented coordinates of the four key nodes.
    let id3 = if grid.size == 3 {7} else {2026};
    let ref0 = if grid.size == 3 {(11,20)} else {(47,30)};
    let ref1 = if grid.size == 3 {(10,22)} else {(29,59)};
    let ref2 = if grid.size == 3 {(12,20)} else {(56,35)};
    // Try orientations until we get a match.
    for n in 0..8 {
        let delta = orient(posn[&1], ref0, n);
        let rc1 = orient(posn[&2], delta, n);
        let rc2 = orient(posn[&3], delta, n);
        let rc3 = orient(posn[&id3], delta, n);
        if rc1 == ref1 && rc2 == ref2 {return rc3};
    }
    panic!("Unable to solve orientation.");
}

const EXAMPLE: &'static str = "\
    7-8
    6-9,8
    1-4,6
    5-7,6,2
    9-2,4
    3-1
    8-3";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 6).unwrap();

    assert_eq!(part1(EXAMPLE), 6);
    assert_eq!(part2(EXAMPLE), (12,22));

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
