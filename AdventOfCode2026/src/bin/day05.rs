/// Advent of Code 2026, Day 4
/// Copyright 2026 by Alex Utter

use aocfetch;
use std::collections::HashSet;
use std::fmt;

const DEBUG_VERBOSE: bool = false;

#[derive(Clone, Copy)]
enum Button {
    App(u64),
    Mul(u64),
    Div(u64),
    Rpl(u64, u64),
    Oct,
    Bksp,
}

impl Button {
    fn parse(input: &str) -> Option<Self> {
        let chars: Vec<char> = input.trim().chars().collect();
        if chars.len() == 1 && let Some(x) = chars[0].to_digit(10) {
            Some(Button::App(x as u64))
        } else if chars.len() == 2 && chars[0] == '*' && let Some(x) = chars[1].to_digit(10) {
            Some(Button::Mul(x as u64))
        } else if chars.len() == 2 && chars[0] == '/' && let Some(x) = chars[1].to_digit(10) {
            Some(Button::Div(x as u64))
        } else if chars.len() == 4 && let Some(x) = chars[0].to_digit(10) && let Some(y) = chars[3].to_digit(10) {
            Some(Button::Rpl(x as u64, y as u64))
        } else if chars.len() == 3 && chars[0] == 'o' {
            Some(Button::Oct)
        } else if chars.len() == 4 && chars[0] == 'b' {
            Some(Button::Bksp)
        } else {
            None
        }
    }

    fn replace(x: u64, y: u64, z:u64) -> u64 {
        // Process each digit, starting from least significant.
        let mut dig = 1u64;
        let mut out = 0u64;
        while dig == 1 || x >= dig {
            let d = (x / dig) % 10;
            out += dig * if d == y {z} else {d};
            dig *= 10;
        }
        return out;
    }

    fn octal(x: u64) -> u64 {
        let mut dec = 1u64;
        let mut oct = 1u64;
        let mut out = 0u64;
        while x >= oct {
            out += dec * ((x / oct) % 8);
            dec *= 10;
            oct *= 8;
        }
        return out;
    }

    fn press(&self, x: u64) -> u64 {
        match self {
            Button::App(y)      => 10 * x + y,
            Button::Mul(y)      => x * y,
            Button::Div(y)      => x / y,
            Button::Rpl(y,z)    => Self::replace(x, *y, *z),
            Button::Oct         => Self::octal(x),
            Button::Bksp        => x / 10,
        }
    }

    fn press_limit(&self, x: u64) -> Option<u64> {
        let y = self.press(x);
        if y < 10000 {Some(y)} else {None}
    }
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Button::App(y)      => write!(f, "[{}]", y),
            Button::Mul(y)      => write!(f, "[*{}]", y),
            Button::Div(y)      => write!(f, "[/{}]", y),
            Button::Rpl(y,z)    => write!(f, "[{}->{}]", y, z),
            Button::Oct         => write!(f, "[oct]"),
            Button::Bksp        => write!(f, "[bksp]"),
        }
    }
}

struct Microwave {
    buttons: Vec<Button>,
    reached: HashSet<u64>,
}

impl Microwave {
    fn new(input: &str) -> Self {
        let buttons: Vec<Button> = input.trim()
            .split(&['[', ']'])
            .filter_map(|s| Button::parse(s))
            .collect();
        let reached: HashSet<u64> = HashSet::from([0]);
        return Microwave { buttons:buttons, reached:reached };
    }

    fn press_all(&self) -> Self {
        let mut next = Microwave { buttons:self.buttons.clone(), reached:HashSet::new() };
        for btn in self.buttons.iter() {
            for &x in self.reached.iter() {
                if let Some(y) = btn.press_limit(x) {
                    next.reached.insert(y);
                }
            }
        }
        return next;
    }
}

impl fmt::Display for Microwave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Buttons: ")?;
        for btn in self.buttons.iter() {
            write!(f, "{}, ", btn)?;
        }
        write!(f, "Reached: ")?;
        for val in self.reached.iter() {
            write!(f, "{}, ", val)?;
        }
        return write!(f, "");
    }
}

fn part1(input: &str) -> u64 {
    let mut state = Microwave::new(input);
    let mut reached = state.reached.clone();
    if DEBUG_VERBOSE { println!("0: {}", state); }
    for n in 0..3 {
        state = state.press_all();
        reached.extend(state.reached.iter().copied());
        if DEBUG_VERBOSE { println!("{}: {}", n+1, state); }
    }
    return reached.into_iter().sum()
}

fn part2(input: &str) -> u64 {
    let mut state = Microwave::new(input);
    let mut reached = state.reached.clone();
    let mut n = 0;
    loop {
        if DEBUG_VERBOSE { println!("{}: {}", n, state); }
        n += 1;
        state = state.press_all();
        let prev_len = reached.len();
        reached.extend(state.reached.iter().copied());
        if reached.len() == prev_len { break; }
    }
    return reached.into_iter().sum()
}

const EXAMPLE: &'static str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

fn main() {
    // Fetch input from server.
    let input = aocfetch::get_data(2026, 5).unwrap();

    assert_eq!(Button::Rpl(0,8).press(101), 181);
    assert_eq!(Button::Rpl(1,8).press(101), 808);
    assert_eq!(Button::Oct.press(123), 173);
    assert_eq!(Button::Oct.press(173), 255);
    assert_eq!(part1(EXAMPLE), 4268);
    assert_eq!(part2(EXAMPLE), 35332647);

    let time = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    println!("Elapsed time: {:.1?}", time.elapsed());
}
