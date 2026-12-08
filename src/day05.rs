use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Inst {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u8, u8),
    Oct,
    Bksp,
}

fn parse_inst(s: &str) -> Option<Inst> {
    let s = s.strip_prefix('[')?;
    let s = s.strip_suffix(']')?;

    match () {
        _ if s == "bksp" => Some(Inst::Bksp),
        _ if s == "oct" => Some(Inst::Oct),
        _ if let Some(s) = s.strip_prefix('*') => Some(Inst::Mul(s.parse().ok()?)),
        _ if let Some(s) = s.strip_prefix('/') => Some(Inst::Div(s.parse().ok()?)),
        _ if let &[a, b'-', b'>', b] = s.as_bytes() => {
            let [a, b] = [a, b].map(|d| d.wrapping_sub(b'0'));
            (a < 10 && b < 10).then_some(Inst::Replace(a, b))
        }
        _ => Some(Inst::Append(s.parse().ok()?)),
    }
}

fn exec(state: u32, inst: Inst) -> u32 {
    let next = match inst {
        Inst::Append(n) => {
            let mut next = state;
            let mut shift = n;
            while shift != 0 {
                shift /= 10;
                next *= 10;
            }
            next + n
        }
        Inst::Mul(n) => state * n,
        Inst::Div(n) => state / n,
        Inst::Replace(a, b) => {
            if a as u32 == state {
                return b as u32;
            }

            let mut prev = state;
            let mut next = 0;
            let mut order = 1;

            while prev != 0 {
                let digit = prev % 10;
                let next_digit = if digit == a as u32 { b as u32 } else { digit };

                prev /= 10;
                next += order * next_digit;
                order *= 10;
            }

            next
        }
        Inst::Oct => {
            let mut prev = state;
            let mut next = 0;
            let mut order = 1;

            while prev != 0 {
                let oct_digit = prev % 8;

                prev /= 8;
                next += order * oct_digit;
                order *= 10;
            }

            next
        }
        Inst::Bksp => state / 10,
    };

    if next > 9999 { state } else { next }
}

pub fn solve_part1(input: String) -> u32 {
    let isa = input
        .split(' ')
        .map(parse_inst)
        .collect::<Option<Vec<Inst>>>()
        .unwrap();

    let mut reachable = HashSet::from([0]);

    for &i1 in &isa {
        let s1 = exec(0, i1);
        reachable.insert(s1);

        for &i2 in &isa {
            let s2 = exec(s1, i2);
            reachable.insert(s2);

            for &i3 in &isa {
                let s3 = exec(s2, i3);
                reachable.insert(s3);
            }
        }
    }

    reachable.into_iter().sum()
}

pub fn solve_part2(input: String) -> u32 {
    let isa = input
        .split(' ')
        .map(parse_inst)
        .collect::<Option<Vec<Inst>>>()
        .unwrap();

    let mut reachable = HashSet::new();
    let mut stack = vec![0];

    while let Some(n) = stack.pop() {
        for m in isa.iter().map(|&inst| exec(n, inst)) {
            if reachable.insert(m) {
                stack.push(m);
            }
        }
    }

    reachable.into_iter().sum()
}

#[test]
fn part1_example() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(solve_part1(input.to_owned()), 4268);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day05").unwrap();
    assert_eq!(solve_part1(input), 23672);
}

#[test]
fn part2_example() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(solve_part2(input.to_owned()), 35332647);
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day05").unwrap();
    assert_eq!(solve_part2(input), 40676585);
}
