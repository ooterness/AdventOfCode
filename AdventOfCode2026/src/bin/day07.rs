/// Advent of Code 2026, Day 7
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::collections::HashMap;

type RowCol = (i64, i64);

enum Relation {
    At(RowCol),
    Offset(usize, RowCol),
    Between(usize, usize),
}

struct Instructions {
    labels: HashMap<String, usize>,
    relations: HashMap<usize, Relation>,
}
    
impl Instructions {
    fn new(input: &str) -> Self {
        let mut result = Instructions {
            labels:HashMap::new(), relations:HashMap::new() };
        for line in input.trim().lines() {
            let tok: Vec<&str> = line.split(&[' ', ','])
                .filter(|s| !s.is_empty()).collect();
            let id = result.get_id(tok[0]);
            if tok.len() == 5 && tok[2] == "at" {
                let row = tok[3].parse::<i64>().unwrap();
                let col = tok[4].parse::<i64>().unwrap();
                result.relations.insert(id, Relation::At((row,col)));
            } else if tok.len() == 6 && tok[4] == "from" {
                let row = tok[2].parse::<i64>().unwrap();
                let col = tok[3].parse::<i64>().unwrap();
                let ref1 = result.get_id(tok[5]);
                result.relations.insert(id, Relation::Offset(ref1, (row,col)));
            } else if tok.len() == 6 && tok[2] == "between" {
                let ref1 = result.get_id(tok[3]);
                let ref2 = result.get_id(tok[5]);
                result.relations.insert(id, Relation::Between(ref1, ref2));
            }
        }
        return result;
    }

    fn get_id(&mut self, label: &str) -> usize {
        let next_id = self.labels.len();
        if let Some(id) = self.labels.get(label) {
            return *id;         // Label already registered
        } else {
            self.labels.insert(String::from(label), next_id);
            return next_id;     // Newly registered label
        }
    }

    fn position_from_index(&self, idx: usize) -> RowCol {
        return match self.relations[&idx] {
            Relation::At(rc) => rc,
            Relation::Offset(id, delta) => {
                let rc = self.position_from_index(id);
                (rc.0 + delta.0, rc.1 + delta.1) }
            Relation::Between(idx1, idx2) => {
                let rc1 = self.position_from_index(idx1);
                let rc2 = self.position_from_index(idx2);
                assert_eq!((rc2.0 - rc1.0) % 2, 0);
                assert_eq!((rc2.1 - rc1.1) % 2, 0);
                ((rc1.0 + rc2.0) / 2, (rc1.1 + rc2.1) / 2) }
        }
    }

    fn position_from_label(&self, label: &str) -> RowCol {
        self.position_from_index(self.labels[label])
    }
}

fn part1(input: &str) -> RowCol {
    Instructions::new(input).position_from_label("SHOVEL")
}

fn part2(_input: &str) -> RowCol {
    (0,0) //???
}

const EXAMPLE: &'static str = "\
    A is at 10606,13707
    B is +17,-161 from A
    C is -91,+60 from D
    E is at 10379,13888
    G is +0,-0 from H
    SHOVEL is between F and C
    F is at 9960,13817
    D is between E and B";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 7).unwrap();

    assert_eq!(part1(EXAMPLE), (10185,13797));

    let time = std::time::Instant::now();
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
