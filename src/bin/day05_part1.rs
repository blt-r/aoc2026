use std::{collections::HashSet, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Inst {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl FromStr for Inst {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix('[').ok_or(())?;
        let s = s.strip_suffix(']').ok_or(())?;

        if s == "bksp" {
            return Ok(Inst::Bksp);
        }

        if s == "oct" {
            return Ok(Inst::Oct);
        }

        if let Some(s) = s.strip_prefix('*') {
            return Ok(Inst::Mul(s.parse().map_err(|_| ())?));
        }

        if let Some(s) = s.strip_prefix('/') {
            return Ok(Inst::Div(s.parse().map_err(|_| ())?));
        }

        if let Some((a, b)) = s.split_once("->") {
            return Ok(Inst::Replace(
                a.parse().map_err(|_| ())?,
                b.parse().map_err(|_| ())?,
            ));
        }

        Ok(Inst::Append(s.parse().map_err(|_| ())?))
    }
}

impl Inst {
    fn exec(self, state: u32) -> u32 {
        match self {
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
        }
    }
}

fn main() {
    let input = std::fs::read_to_string("inputs/day05").unwrap();

    let isa = input
        .split(' ')
        .map(FromStr::from_str)
        .collect::<Result<Vec<Inst>, ()>>()
        .unwrap();

    let mut reachable = HashSet::from([0]);

    for i1 in &isa {
        let s1 = i1.exec(0);
        reachable.insert(s1);

        for i2 in &isa {
            let s2 = i2.exec(s1);
            reachable.insert(s2);

            for i3 in &isa {
                let s3 = i3.exec(s2);
                reachable.insert(s3);
            }
        }
    }

    println!("{}", reachable.into_iter().sum::<u32>());
}
