#[derive(Debug, Clone, Copy)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn passes(self, acc: i64) -> bool {
        match self {
            Cond::Lt(arg) => acc < arg,
            Cond::Gt(arg) => acc > arg,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Inst {
    add: i64,
    negate: bool,
    cond: Option<Cond>,
}

fn parse_inst(line: &str) -> Inst {
    let mut tokens = line.split(' ').peekable();
    assert_eq!(tokens.next(), Some("acc"));
    assert_eq!(tokens.next(), Some("="));

    let op1 = tokens.next().unwrap();

    let (negate, add) = if op1 == "acc" {
        assert_eq!(tokens.next(), Some("+"));
        let add = tokens.next().unwrap().parse::<i64>().unwrap();
        (false, add)
    } else {
        let add = op1.parse::<i64>().unwrap();
        assert_eq!(tokens.next(), Some("-"));
        assert_eq!(tokens.next(), Some("acc"));
        (true, add)
    };

    let cond = tokens.next().map(|if_| {
        assert_eq!(if_, "if");
        assert_eq!(tokens.next(), Some("acc"));
        let sign = tokens.next().unwrap();
        let arg = tokens.next().unwrap().parse::<i64>().unwrap();

        match sign {
            "<" => Cond::Lt(arg),
            ">" => Cond::Gt(arg),
            _ => panic!(),
        }
    });

    Inst { add, negate, cond }
}

pub fn solve_part1(program: &str) -> i64 {
    let mut acc = 2026;
    for line in program.split_terminator('\n') {
        let inst = parse_inst(line);

        match inst.cond {
            Some(cond) if !cond.passes(acc) => continue,
            _ => (),
        }

        acc = match inst.negate {
            true => inst.add - acc,
            false => acc + inst.add,
        }
    }

    acc
}

/// way too slow, doesn't work
pub fn solve_part2(program: &str) -> usize {
    let mut accs = Vec::from([2026]);
    let mut accs_next = Vec::new();

    for line in program.split_terminator('\n').rev() {
        let inst = parse_inst(line);

        match inst.cond {
            None => accs_next.extend(accs.iter().map(|&next| match inst.negate {
                true => inst.add - next,
                false => next - inst.add,
            })),
            Some(cond) => accs_next.extend(accs.iter().flat_map(|&next| {
                let prev = match inst.negate {
                    true => inst.add - next,
                    false => next - inst.add,
                };

                let then_branch = cond.passes(prev).then_some(prev);
                let else_branch = (!cond.passes(next)).then_some(next);

                [then_branch, else_branch].into_iter().flatten()
            })),
        };

        accs_next.sort();
        accs_next.dedup();
        std::mem::swap(&mut accs, &mut accs_next);
        accs_next.clear();
    }

    accs.len()
}

#[cfg(test)]
static EXAMPLE: &str = "\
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

#[test]
fn part1_example() {
    let answer = solve_part1(EXAMPLE);
    assert_eq!(answer, 3545);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day11").unwrap();
    let answer = solve_part1(&input);
    assert_eq!(answer, 38347073);
}

#[test]
fn part2_example() {
    let answer = solve_part2(EXAMPLE);
    assert_eq!(answer, 40);
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day11").unwrap();
    let answer = solve_part2(&input);
    assert_eq!(answer, 0);
}
