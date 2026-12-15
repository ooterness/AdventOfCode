/// Advent of Code 2026, Day 11
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::collections::HashSet;

static DEBUG_VERBOSE: bool = false;

enum Opcode {
    Add(i64),
    Sub(i64),
}

enum Condition {
    Always,
    IfLt(i64),
    IfGt(i64),
}

struct Instruction {
    opcode: Opcode,
    cond: Condition,
}

impl Instruction {
    fn new(line: &str) -> Self {
        // Tokenize the string and sanity-check.
        let tok: Vec<&str> = line.trim().split(' ').collect();
        assert!(tok.len() == 5 || tok.len() == 9);
        // Decode the opcode.
        let opcode: Opcode = if tok[3] == "+" {
            Opcode::Add(tok[4].parse().unwrap())
        } else if tok[3] == "-" {
            Opcode::Sub(tok[2].parse().unwrap())
        } else {
            panic!("Invalid opcode: {}", line);
        };
        // Decode the conditional, if present.
        let cond: Condition = if tok.len() == 5 {
            Condition::Always
        } else if tok[7] == "<" {
            Condition::IfLt(tok[8].parse().unwrap())
        } else if tok[7] == ">" {
            Condition::IfGt(tok[8].parse().unwrap())
        } else {
            panic!("Invalid conditional: {}", line);
        };
        return Instruction { opcode, cond };
    }

    fn exec(&self, acc:i64) -> bool {
        match self.cond {
            Condition::Always  => true,
            Condition::IfLt(k) => acc < k,
            Condition::IfGt(k) => acc > k,
        }
    }

    fn fwd(&self, acc:i64) -> i64 {
        if self.exec(acc) {
            return match self.opcode {
                Opcode::Add(k) => acc + k,
                Opcode::Sub(k) => k - acc,
            };
        } else {
            return acc;
        }
    }

    fn rev(&self, acc: HashSet<i64>) -> HashSet<i64> {
        // TODO: This solves the example but will take many hours for
        // the full input as the number of options grows exponentially.
        let mut result = HashSet::new();
        for y in acc.into_iter() {
            // Assuming the instruction was executed, what would acc have been?
            let x = match self.opcode {
                Opcode::Add(k) => y - k,
                Opcode::Sub(k) => k - y,
            };
            // Would the conditional have fired?
            if self.exec(x)     { result.insert(x); }
            if !self.exec(y)    { result.insert(y); }
        }
        if DEBUG_VERBOSE {
            println!("{} items: {:?}", result.len(), result);
        }
        return result;
    }
}

struct Program {
    lines: Vec<Instruction>,
}

impl Program {
    fn new(input: &str) -> Self {
        let prog = input.trim().lines()
            .map(|line| Instruction::new(line)).collect();
        Program { lines: prog }
    }
    
    fn fwd(&self, init: i64) -> i64 {
        self.lines.iter()
            .fold(init, |acc, line| line.fwd(acc))
    }

    fn rev(&self, result: i64) -> HashSet<i64> {
        let init = HashSet::from([result]);
        self.lines.iter().rev()
            .fold(init, |acc, line| line.rev(acc))
    }
}

fn part1(input: &str) -> i64 {
    Program::new(input).fwd(2026)
}

fn part2(input: &str) -> usize {
    Program::new(input).rev(2026).iter().count()
}

const EXAMPLE: &'static str = "\
    acc = acc + 48 if acc < 460
    acc = 1538 - acc
    acc = 2109 - acc if acc > 1055
    acc = acc + 513
    acc = acc + -8 if acc > 1554
    acc = 3937 - acc
    acc = 4773 - acc if acc > 2385
    acc = acc + 1 if acc > 2380
    acc = 4765 - acc if acc < 2382
    acc = acc + -1 if acc < 2384
    acc = 4769 - acc if acc < 2385
    acc = acc + -359";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 11).unwrap();

    assert_eq!(part1(EXAMPLE), 3545);
    assert_eq!(part2(EXAMPLE), 40);

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
