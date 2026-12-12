/// Advent of Code 2026, Day 7
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::collections::HashMap;

const DEBUG_VERBOSE: bool = false;

type RowCol = (i64, i64);

// An equation representing one row of a sparse matrix,
// i.e., representing the form sum(k[n] * x[n]) = y[0].
#[derive(Clone)]
struct Equation {
    wts: HashMap<usize, i64>,   // Weights (scalars only)
    y: RowCol,                  // Sum result (vector)
}

impl Equation {
    // Empty equation.
    fn zero() -> Self {
        Equation { wts: HashMap::new(), y:(0,0) }
    }

    // "A is at 10606,13707" -> A = (10605,13707)
    fn new_at(id0:usize, rc:RowCol) -> Self {
        Equation { wts: HashMap::from([(id0,1)]), y:rc }
    }

    // "A is +17,-161 from B" -> A - B = (17,-161)
    fn new_from(id0:usize, id1:usize, delta:RowCol) -> Self {
        Equation { wts: HashMap::from([(id0,1), (id1,-1)]), y:delta }
    }

    // "A is between B and C" -> 2A - B - C = (0,0)
    fn new_between(id0:usize, id1:usize, id2:usize) -> Self {
        Equation { wts: HashMap::from([(id0,2), (id1,-1), (id2,-1)]), y:(0,0) }
    }

    // Number of columns in this matrix row.
    fn count_cols(&self) -> usize {
        self.wts.keys().map(|c| c+1).max().unwrap_or(0usize)
    }

    // Vector addition: self += scale * other.
    fn add(&mut self, scale:i64, other:&Equation) {
        self.y.0 += scale * other.y.0;
        self.y.1 += scale * other.y.1;
        for (col,wt) in other.wts.iter() {
            let x = self.wts.entry(*col).or_insert(0);
            *x += scale * wt;
            if *x == 0 { self.wts.remove(col); }
        }
    }

    // Vector scaling: self *= scale.
    fn scale(&mut self, scale:i64) {
        self.y.0 *= scale;
        self.y.1 *= scale;
        for wt in self.wts.values_mut() {
            *wt *= scale;
        }
    }

    // Using another equation, scale and add to eliminate one column.
    // (For simplicity, use shortcut heuristic instead of true LCM.)
    fn eliminate(&mut self, col:&usize, other:&Equation) {
        if let Some(&x1) = self.wts.get(col)
        && let Some(&x2) = other.wts.get(col) {
            let lcm = if x1 % x2 == 0 { x1.abs() }
                 else if x2 % x1 == 0 { x2.abs() }
                 else { (x1 * x2).abs() };
            let k1 = lcm / x1;
            let k2 = lcm / x2;
            self.scale(k1);
            self.add(-k2, other);
            if let Some(x) = self.wts.get(col) {
                panic!("Bad col[{}] = {} = {}*{} + {}*{}", col, x, x1, k1, x2, -k2);
            }
        }
        assert_eq!(self.wts.get(col), None);
    }

    // Does this equation have a unique solution?
    fn solve(&self, col:&usize) -> Option<RowCol> {
        if let Some(div) = self.wts.get(col) && self.wts.len() == 1 {
            if self.y.0 % div != 0 || self.y.1 % div != 0 {
                println!("Warning: Loss of precision in solution {}", col);
            }
            return Some((self.y.0 / div, self.y.1 / div));
        }
        return None;
    }

    // Print this equation for diagnostics.
    fn print(&self) {
        let mut cols: Vec<usize> = self.wts.keys().cloned().collect();
        cols.sort();
        for (n, c) in cols.iter().enumerate() {
            if n > 0 { print!(" + "); }
            print!("{}*x[{}]", self.wts[c], *c);
        }
        println!(" = ({}, {})", self.y.0, self.y.1);
    }
}

struct Matrix {
    eqvec: Vec<Equation>,
    ref_rows: Vec<(usize, usize)>,
}

impl Matrix {
    fn new() -> Self {
        Matrix { eqvec: Vec::new(), ref_rows: Vec::new() }
    }

    // Matrix width is derived from the maximum column index.
    fn count_cols(&self) -> usize {
        self.eqvec.iter()
            .map(|eq| eq.count_cols())
            .max().unwrap_or(0usize)
    }

    // Matrix height is simply the number of equations.
    fn count_rows(&self) -> usize {
        self.eqvec.len()
    }

    // Print this matrix and its critical rows for diagnostics.
    fn print(&self, label:&str) {
        println!("{}: ", label);
        for (r,eq) in self.eqvec.iter().enumerate() {
            print!("Row {}: ", r);
            eq.print();
        }
        println!("Ref: {:?}", self.ref_rows);
    }

    // Reduce this set of equations to row-echelon form.
    // https://en.wikipedia.org/wiki/Gaussian_elimination
    fn gauss_jordan(&mut self) {
        if DEBUG_VERBOSE { self.print("Before"); }
        let max_col = self.count_cols();
        let max_row = self.count_rows();
        let mut row = 0usize;
        let mut col = 0usize;
        while row < max_row && col < max_col {
            // Find all rows (if any) with weights in the active column.
            let matching_rows: Vec<usize> = self.eqvec.iter().enumerate()
                .filter(|(r,eq)| *r >= row && eq.wts.contains_key(&col))
                .map(|(r,_)| r).collect();
            for (n,&r) in matching_rows.iter().enumerate() {
                if n == 0 {
                    // Swap first matching row to row-echelon position.
                    if r != row {
                        (self.eqvec[row], self.eqvec[r]) = (self.eqvec[r].clone(), self.eqvec[row].clone());
                    }
                    // Force leading coefficient to be positive for readability.
                    let lead_wt = self.eqvec[row].wts[&col];
                    self.eqvec[row].scale(lead_wt.signum());
                } else {
                    // Gaussian elimination on all subsequent rows.
                    let tmp = self.eqvec[row].clone();
                    self.eqvec[r].eliminate(&col, &tmp);
                }
            }
            // Move to next row and/or column...
            if matching_rows.len() > 0 {
                // Note the row index used for solving this column.
                self.ref_rows.push((col, row));
                row += 1;
                col += 1;
            } else {
                // Skip this column, no matching entries.
                col += 1;
            }
        }
        if DEBUG_VERBOSE { self.print("After"); }
    }

    // Given a row-echelon matrix, attempt to solve one column.
    fn solve(&self, col:&usize) -> Option<RowCol> {
        let mut tmp = Equation::zero();
        for (c,r) in self.ref_rows.iter() {
            if *c == *col {
                if DEBUG_VERBOSE { print!("Ref {}-{}: ", c, r); self.eqvec[*r].print(); }
                tmp.add(1, &self.eqvec[*r]);
            } else if *c > *col {
                if DEBUG_VERBOSE { print!("Sub {}-{}: ", c, r); self.eqvec[*r].print(); }
                tmp.eliminate(c, &self.eqvec[*r]);
                if DEBUG_VERBOSE { print!("Eql {}-{}: ", c, r); tmp.print(); }
            }
        }
        return tmp.solve(col);
    }
}

struct Instructions {
    id2label: HashMap<usize, String>,
    label2id: HashMap<String, usize>,
    matrix: Matrix,
}
    
impl Instructions {
    fn new(input: &str) -> Self {
        let mut result = Instructions {
            id2label: HashMap::new(),
            label2id: HashMap::new(),
            matrix: Matrix::new(),
        };
        for line in input.trim().lines() {
            let tok: Vec<&str> = line.split(&[' ', ','])
                .filter(|s| !s.is_empty()).collect();
            let id0 = result.get_id(tok[0]);
            if tok.len() == 5 && tok[2] == "at" {
                let row = tok[3].parse::<i64>().unwrap();
                let col = tok[4].parse::<i64>().unwrap();
                result.matrix.eqvec.push(Equation::new_at(id0, (row, col)));
            } else if tok.len() == 6 && tok[4] == "from" {
                let row = tok[2].parse::<i64>().unwrap();
                let col = tok[3].parse::<i64>().unwrap();
                let id1 = result.get_id(tok[5]);
                result.matrix.eqvec.push(Equation::new_from(id0, id1, (row, col)));
            } else if tok.len() == 6 && tok[2] == "between" {
                let id1 = result.get_id(tok[3]);
                let id2 = result.get_id(tok[5]);
                result.matrix.eqvec.push(Equation::new_between(id0, id1, id2));
            }
        }
        result.matrix.gauss_jordan();
        if DEBUG_VERBOSE {
            let mut id_sort: Vec<(&usize,&String)> = result.id2label.iter().collect();
            id_sort.sort();
            for (id, label) in id_sort.iter() {
                println!("{} = {} -> {:?}", label, id, result.matrix.solve(id));
            }
        }
        return result;
    }

    fn get_id(&mut self, label: &str) -> usize {
        let next_id = self.label2id.len();
        if let Some(id) = self.label2id.get(label) {
            return *id;         // Label already registered
        } else {
            self.id2label.insert(next_id, String::from(label));
            self.label2id.insert(String::from(label), next_id);
            return next_id;     // Newly registered label
        }
    }

    fn position_from_label(&self, label: &str) -> RowCol {
        let id = self.label2id.get(label).unwrap();
        return self.matrix.solve(id).unwrap();
    }
}

fn part1(input: &str) -> RowCol {
    Instructions::new(input).position_from_label("SHOVEL")
}

fn part2(input: &str) -> RowCol {
    Instructions::new(input).position_from_label("X")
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
