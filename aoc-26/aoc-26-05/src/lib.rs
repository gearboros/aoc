use std::collections::HashSet;

#[derive(Debug)]
enum Command {
    APPEND(usize),
    MULT(usize),
    DIV(usize),
    REP((usize,usize)),
    OCT,
    TEN
}

impl Command {
    pub fn apply(&self, val: usize) -> usize {
        match &self {
            Command::APPEND(x) => {
                if val == 0 {
                    *x
                } else {
                    val * 10 + x
                }
            }
            Command::MULT(x) => {
                val * x
            }
            Command::DIV(x) => {
                val / x
            }
            // REP & OCT without allocating Strings
            Command::REP((x, y)) => {
                if val == 0 {
                    return if *x == 0 { *y } else { 0 };
                }
                // rebuild val into out digit by digit with % and replacing if necessary
                let mut v = val;
                let mut out = 0;
                let mut place = 1;
                while v > 0 {
                    let d = v % 10;
                    let d = if d == *x { *y } else { d };
                    out += d * place;
                    v /= 10;
                    place *= 10;
                }
                out
            }
            Command::OCT => {
                // octal digits read back as a decimal number
                let mut v = val;
                let mut out = 0;
                let mut place = 1;
                while v > 0 {
                    out += (v % 8) * place;
                    v /= 8;
                    place *= 10;
                }
                out
            }
            // nicer to read but only half as fast
            // Command::REP((x, y)) => {
            //     let t = val.to_string();
            //     let t = t.replace(char::from_digit(*x as u32, 10).unwrap(), &char::from_digit(*y as u32, 10).unwrap().to_string());
            //     t.parse().unwrap()
            // }
            // Command::OCT => {
            //     format!("{:o}", val).parse().unwrap()
            // }
            Command::TEN => {
                val / 10
            }
        }
    }
}

pub fn solve(input: &str) -> (usize, usize) {
    let cmds: Vec<Command> = parse_commands(input);
    let values = breadth_first(&cmds, 3);
    let more_values = different_breadth_first(&cmds, 4);
    (values.iter().sum(), more_values.iter().sum())
}

fn different_breadth_first(cmds: &Vec<Command>, digits: i32) -> HashSet<usize> {
    let max: usize = "9".repeat(digits as usize).parse().unwrap();
    let mut states: HashSet<usize> = HashSet::new();
    let mut current: Vec<usize> = vec![0; digits as usize];

    while !current.is_empty() {
        let mut next = Vec::new();
        for &value in &current {
            for cmd in cmds {
                let new_val = cmd.apply(value);
                if new_val <= max && states.insert(new_val) {
                    next.push(new_val);
                }
            }
        }
        current = next;
    }

    states
}

fn breadth_first(cmds: &Vec<Command>, depth: i32) -> HashSet<usize> {
    let mut states: HashSet<usize> = HashSet::new();
    let mut current: Vec<usize> = vec![0usize];

    for _ in 0..depth {
        let mut next = Vec::new();
        for value in &current {
            for cmd in cmds {
                match cmd.apply(*value) {
                    new_val => {
                        if states.insert(new_val) {
                            next.push(new_val);
                        }
                    }
                }
            }
        }

        if next.is_empty() {
            break;
        }
        current = next;
    }
    states
}

fn parse_commands(p0: &str) -> Vec<Command> {
    p0.split_whitespace().into_iter().map(|inp: &str| {
        match inp {
            s if s.contains('o') => Command::OCT,
            s if s.contains('b') => Command::TEN,
            s if s.contains('/') => Command::DIV(s.chars().nth(2).unwrap().to_digit(10).unwrap() as usize),
            s if s.contains('-') => Command::REP(
                (s.chars().nth(1).unwrap().to_digit(10).unwrap() as usize, s.chars().nth(4).unwrap().to_digit(10).unwrap() as usize)),
            s if s.contains('*') => Command::MULT(s.chars().nth(2).unwrap().to_digit(10).unwrap() as usize),
            s => Command::APPEND(s.chars().nth(1).unwrap().to_digit(10).unwrap() as usize),
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input() {
        assert_eq!(solve(include_str!("testinput")), (4268, 35332647));
    }

    #[test]
    fn real() {
        assert_eq!(solve(include_str!("input")), (15355, 43548514));
    }
}
