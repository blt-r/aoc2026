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

pub fn solve_part2(program: &str) -> u64 {
    let mut ranges = Vec::from([(2026, 2026)]);
    let mut ranges_next = Vec::new();

    let intersect = |(a1, b1): (i64, i64), (a2, b2): (i64, i64)| {
        let (a, b) = (Ord::max(a1, a2), Ord::min(b1, b2));
        (a <= b).then_some((a, b))
    };

    for line in program.split_terminator('\n').rev() {
        let inst = parse_inst(line);
        let c = inst.add;

        match inst.cond {
            None => ranges_next.extend(ranges.iter().map(|&(a, b)| match inst.negate {
                true => (c - b, c - a),
                false => (a - c, b - c),
            })),
            Some(cond) => ranges_next.extend(ranges.iter().flat_map(|&(a, b)| {
                let (a1, b1) = match inst.negate {
                    true => (c - b, c - a),
                    false => (a - c, b - c),
                };

                let (then_range, else_range) = match cond {
                    Cond::Lt(x) => ((i64::MIN, x - 1), (x, i64::MAX)),
                    Cond::Gt(x) => ((x + 1, i64::MAX), (i64::MIN, x)),
                };

                let then_branch = intersect(then_range, (a1, b1));
                let else_branch = intersect(else_range, (a, b));

                [then_branch, else_branch].into_iter().flatten()
            })),
        };

        ranges_next.sort();
        ranges.clear();

        ranges.push(ranges_next[0]);

        for &next in &ranges_next[1..] {
            let prev = ranges.last_mut().unwrap();
            if prev.1 >= next.0 - 1 {
                prev.1 = next.1;
            } else {
                ranges.push(next);
            }
        }

        ranges_next.clear();
    }

    ranges.into_iter().map(|(a, b)| (b - a + 1) as u64).sum()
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
    assert_eq!(answer, 144549295777798);
}
