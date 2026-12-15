/// Advent of Code 2026, Day 11
/// Copyright 2026 by Alex Utter

use aocfetch;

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
            Condition::IfLt(x) => acc < x,
            Condition::IfGt(x) => acc > x,
        }
    }

    fn run(&self, acc:i64) -> i64 {
        if self.exec(acc) {
            return match self.opcode {
                Opcode::Add(x) => acc + x,
                Opcode::Sub(x) => x - acc,
            };
        } else {
            return acc;
        }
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
    
    fn run(&self, init: i64) -> i64 {
        self.lines.iter().fold(init, |acc, line| line.run(acc))
    }
}

fn part1(input: &str) -> i64 {
    Program::new(input).run(2026)
}

fn part2(_input: &str) -> i64 {
    0 //???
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

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
