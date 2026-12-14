/// Advent of Code 2026, Day 10
/// Copyright 2026 by Alex Utter
// TODO: 1402544052 is too high :(

use aocfetch;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;

static DEBUG_VERBOSE: bool = false;

type RowCol = (i64, i64);

// Manhattan distance between two RowCol coordinates.
fn dist(rc1: &RowCol, rc2: &RowCol) -> usize {
    ((rc1.0 - rc2.0).abs() + (rc1.1 - rc2.1).abs()) as usize
}

// State variable for the psuedo-A* search algorithm.
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Node {
    estm: usize,        // Distance traveled + estimated remaining distance
    cost: usize,        // Distance traveled (i.e., total cost)
    posn: Vec<RowCol>,  // Position of each robot
    goal: Vec<RowCol>,  // Position of each goal
}

impl Node {
    fn is_solved(&self) -> bool {
        self.posn.iter().enumerate()
            .all(|(n,rc)| *rc == self.goal[n])
    }
}

// A maze with initial positions of each goal, robot, and wall.
struct Maze {
    goals: Vec<RowCol>,
    robots: Vec<RowCol>,
    walls: HashSet<RowCol>,
    rows: usize,
    cols: usize,
}

impl Maze {
    // Create an empty Maze object.
    fn new() -> Self {
        Maze {
            goals: Vec::new(),
            robots: Vec::new(),
            walls: HashSet::new(),
            rows: 0usize,
            cols: 0usize,
        }
    }

    // Parse a multi-part input into separate mazes.
    // Note: Assume a simple left-to-right mapping of goals.
    fn parse(input: &str) -> Vec<Maze> {
        let mut result = Vec::new();
        let mut tmp = Maze::new();
        let mut r0 = 0usize;
        for (r,line) in input.trim().lines().enumerate() {
            if line.trim().is_empty() {
                result.push(tmp);
                tmp = Maze::new();
                r0 = r+1;
            } else {
                for (c,ch) in line.trim().chars().enumerate() {
                    let rc = ((r-r0) as i64, c as i64);
                    tmp.rows = std::cmp::max(r+1-r0, tmp.rows);
                    tmp.cols = std::cmp::max(c+1, tmp.cols);
                    match ch {
                        'S' => {tmp.goals.push(rc);},
                        '@' => {tmp.robots.push(rc);},
                        '#' => {tmp.walls.insert(rc);},
                        _   => {},
                    };
                }
            }
        }
        result.push(tmp);
        return result;
    }

    // Print search state for diagnostics.
    fn print(&self, node: &Node) {
        println!("Generation {}, estimate {}", node.cost, node.estm);
        for r in 0..self.rows {
            print!("  ");
            for c in 0..self.cols {
                let rc = (r as i64, c as i64);
                if self.walls.contains(&rc) {
                    print!("#");
                } else if node.posn.contains(&rc) {
                    print!("@");
                } else if node.goal.contains(&rc) {
                    print!("S");
                } else {
                    print!(".");
                }
            }
            println!();
        }
    }

    // Calculate the new state after a single movement command.
    fn command_one(&self, node: &Node, delta: RowCol) -> Node {
        let new_posn: Vec<RowCol> = node.posn.iter().enumerate()
            .map(|(n,&rc)| (n, (rc.0+delta.0, rc.1+delta.1)))
            .map(|(n,rc)| if self.walls.contains(&rc) {node.posn[n]} else {rc})
            .collect();
        let rem_dist: usize = new_posn.iter().enumerate()
            .map(|(n,rc)| dist(rc, &self.goals[n]))
            .sum();
        return Node {
            estm: 2*node.cost + rem_dist,
            cost: node.cost + 1,
            posn: new_posn,
            goal: node.goal.clone(),
        };
    }

    // Calculate the new state for each possible movement.
    // (i.e., An array of new states for north, south, west, east.)
    fn command_all(&self, node: &Node) -> [Node;4] {
        [(-1,0), (1,0), (0,-1), (0,1)]
            .map(|delta| self.command_one(node, delta))
    }

    // Starting from the designated robot(s), find the shortest path
    // so that all robots reach a shelter.  (Both real and example
    // inputs have separate arenas for each robot, so there's no need
    // to consider collisions or other conflicts.)
    fn search(&self, start: Vec<RowCol>, goals: Vec<RowCol>) -> usize {
        // Using a modified A* algorithm, with Manhattan distance
        // to the assigned goal as the estimation heuristic.
        let mut cost = HashMap::<Vec<RowCol>, usize>::new();
        let mut heap = BinaryHeap::<Reverse<Node>>::new();
        cost.insert(start.clone(), 0usize);
        heap.push(Reverse(Node{
            estm: 0usize,
            cost: 0usize,
            posn: start,
            goal: goals,
        }));
        while let Some(Reverse(node)) = heap.pop() {
            if DEBUG_VERBOSE { self.print(&node); }
            for next in self.command_all(&node) {
                if next.is_solved() {
                    if DEBUG_VERBOSE { println!("Solved: {} steps", next.cost); }
                    return next.cost;
                }
                let prev = cost.entry(next.posn.clone()).or_insert(usize::MAX);
                if next.cost < *prev {
                    *prev = next.cost;
                    heap.push(Reverse(next));
                }
            }
        }
        return usize::MAX;
    }

    // Sum of minimum distance for each robot, considered separately.
    fn part1(&self) -> usize {
        self.robots.iter().cloned().enumerate()
            .map(|(n,rc)| self.search(vec![rc], vec![self.goals[n]])).sum()
    }

    // Minimum instructions for moving all robots simultaneously.
    fn part2(&self) -> usize {
        self.search(self.robots.clone(), self.goals.clone())
    }
}

fn part1(input: &str) -> usize {
    Maze::parse(input).iter().map(|m| m.part1()).product()
}

fn part2(input: &str) -> usize {
    Maze::parse(input).iter().map(|m| m.part2()).product()
}

const EXAMPLE: &'static str = "\
    ###################
    #@#...#@....#@....#
    #.#.#.#.###.#.#####
    #...#.#.#.#.#.#...#
    #.#####.#.#.#.#.#.#
    #....S#...#S#...#S#
    ###################

    #########################
    #@..#.#@....#@..#.#@....#
    #.###.#.#####.#.#.#####.#
    #.....#.#...#.#.#.#.#...#
    #####.#.#.###.###.#.#.###
    #....S#....S#....S#....S#
    #########################

    #########################
    #@..#...#@....#.#@......#
    #.#.#.#.#.#####.#.#.#####
    #.#...#.#.#.....#.#.....#
    #.#######.#.###.#.#####.#
    #...#...#.#...#.#.#...#.#
    #.#.#.###.###.#.#.###.#.#
    #.#....S#.....#S#...#..S#
    #########################";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 10).unwrap();

    assert_eq!(part1(EXAMPLE), 48384);
    assert_eq!(part2(EXAMPLE), 21*16*34);

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
