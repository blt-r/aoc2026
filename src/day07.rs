use std::collections::HashMap;

type Coords = (i32, i32);

#[derive(Debug, PartialEq, Eq, Default, Hash, Clone, Copy)]
struct LocName(u64);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct LocId(u16);

#[derive(Debug, Clone, Copy)]
enum Definiton {
    Coords(Coords),
    Offset(Coords, LocId),
    Between(LocId, LocId),
}

const SHOVEL: LocName = LocName(u64::from_ne_bytes(*b"SHOVEL\0\0"));
const GIANT_X: LocName = LocName(u64::from_ne_bytes(*b"X\0\0\0\0\0\0\0"));

fn eat_token<'a>(input: &mut &'a str) -> &'a str {
    match input.split_once(|c: char| c.is_ascii_whitespace()) {
        Some((token, rest)) => {
            *input = rest;
            token
        }
        None => {
            let token = *input;
            *input = "";
            token
        }
    }
}

fn eat_prefix(input: &mut &str, prefix: &str) -> Option<()> {
    *input = input.strip_prefix(prefix)?;
    Some(())
}

fn parse_loc(input: &mut &str) -> Option<LocName> {
    let loc = eat_token(input);
    let mut buf = [0; 8];
    buf.get_mut(0..loc.len())?.copy_from_slice(loc.as_bytes());

    Some(LocName(u64::from_ne_bytes(buf)))
}

fn parse_coords(input: &mut &str) -> Option<Coords> {
    let coords = eat_token(input);
    let (x, y) = coords.split_once(',')?;
    let coords = (x.parse().ok()?, y.parse().ok()?);
    Some(coords)
}

#[derive(Debug, Default)]
struct SymbolTable {
    table: HashMap<LocName, LocId>,
}

impl SymbolTable {
    fn get_id(&mut self, name: LocName) -> LocId {
        let new = LocId(self.table.len() as u16);
        *self.table.entry(name).or_insert(new)
    }
}

fn parse_def(input: &str, syms: &mut SymbolTable) -> Option<(LocId, Definiton)> {
    let mut state = input;
    let input = &mut state;

    let lhs = syms.get_id(parse_loc(input)?);

    let def = match () {
        _ if eat_prefix(input, "is at ").is_some() => {
            let coords = parse_coords(input)?;
            Definiton::Coords(coords)
        }

        _ if eat_prefix(input, "is between ").is_some() => {
            let loc1 = syms.get_id(parse_loc(input)?);
            eat_prefix(input, "and ")?;
            let loc2 = syms.get_id(parse_loc(input)?);
            Definiton::Between(loc1, loc2)
        }

        _ if eat_prefix(input, "is ").is_some() => {
            let offset = parse_coords(input)?;
            eat_prefix(input, "from ")?;
            let loc = syms.get_id(parse_loc(input)?);
            Definiton::Offset(offset, loc)
        }

        () => return None,
    };

    Some((lhs, def))
}

fn get_elem<T: Default + Clone>(vec: &mut Vec<T>, id: LocId) -> &mut T {
    vec.resize(std::cmp::max(vec.len(), (id.0 + 1) as usize), T::default());
    &mut vec[id.0 as usize]
}

fn parse_instructions(input: &str) -> Option<(Vec<Vec<Definiton>>, SymbolTable)> {
    let mut syms = SymbolTable::default();
    let mut instructions = Vec::<Vec<Definiton>>::new();

    for inst in input.lines() {
        let (lhs, def) = parse_def(inst, &mut syms)?;
        get_elem(&mut instructions, lhs).push(def);
    }

    get_elem(&mut instructions, LocId(syms.table.len() as u16));
    Some((instructions, syms))
}

fn find_naive(
    defs: &[Vec<Definiton>],
    coords_map: &mut Vec<Option<Coords>>,
    loc: LocId,
) -> Option<Coords> {
    if let Some(coords) = coords_map[loc.0 as usize] {
        return Some(coords);
    }

    let compute = |&def| match def {
        Definiton::Coords(coords) => Some(coords),
        Definiton::Offset((dx, dy), from) => {
            let (x, y) = find_naive(defs, coords_map, from)?;
            Some((x + dx, y + dy))
        }
        Definiton::Between(loc1, loc2) => {
            let (x1, y1) = find_naive(defs, coords_map, loc1)?;
            let (x2, y2) = find_naive(defs, coords_map, loc2)?;
            Some(((x1 + x2) / 2, (y1 + y2) / 2))
        }
    };

    let found = defs[loc.0 as usize].iter().find_map(compute)?;

    coords_map[loc.0 as usize] = Some(found);
    Some(found)
}

pub fn solve_part1(input: String) -> Coords {
    let (defs, syms) = parse_instructions(&input).unwrap();
    let mut coords_map: Vec<Option<Coords>> = vec![None; defs.len()];
    let shovel = *syms.table.get(&SHOVEL).unwrap();
    find_naive(&defs, &mut coords_map, shovel).unwrap()
}

fn find_z3(defs: &[Vec<Definiton>], id: LocId) -> Coords {
    use z3::ast::Real;
    let real = |i: i32| Real::from_rational(i as i64, 1);

    let z3_symbols = Vec::from_fn(defs.len(), |loc_id| Real::new_const(loc_id as u32));

    let x_solver = z3::Solver::new();
    let y_solver = z3::Solver::new();

    let assertions = defs
        .iter()
        .enumerate()
        .flat_map(|(id, id_defs)| id_defs.iter().map(move |&def| (LocId(id as u16), def)));

    for (id, eq) in assertions {
        let sym = &z3_symbols[id.0 as usize];
        match eq {
            Definiton::Coords((x, y)) => {
                x_solver.assert(sym.eq(real(x)));
                y_solver.assert(sym.eq(real(y)));
            }
            Definiton::Offset((dx, dy), from) => {
                let from_sym = &z3_symbols[from.0 as usize];
                x_solver.assert(sym.eq(from_sym + real(dx)));
                y_solver.assert(sym.eq(from_sym + real(dy)));
            }
            Definiton::Between(loc1, loc2) => {
                // sym = (sym1 + sym2) / 2
                let sym1 = &z3_symbols[loc1.0 as usize];
                let sym2 = &z3_symbols[loc2.0 as usize];
                x_solver.assert((sym * real(2)).eq(sym1 + sym2));
                y_solver.assert((sym * real(2)).eq(sym1 + sym2));
            }
        }
    }

    let target = &z3_symbols[id.0 as usize];

    let integer_solution =
        |solver: z3::Solver| solver.solutions(target, true).next().unwrap().approx_f64() as i32;

    let x = integer_solution(x_solver);
    let y = integer_solution(y_solver);

    (x, y)
}

pub fn solve_part2(input: String) -> Coords {
    let (defs, syms) = parse_instructions(&input).unwrap();
    let giant_x = *syms.table.get(&GIANT_X).unwrap();
    find_z3(&defs, giant_x)
}

#[test]
fn part1_example() {
    let input = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    assert_eq!(solve_part1(input.to_owned()), (10185, 13797));
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day07").unwrap();
    assert_eq!(solve_part1(input), (17179, 18476))
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day07").unwrap();
    assert_eq!(solve_part2(input), (14955, 13453));
}
