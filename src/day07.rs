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

fn find_coords(
    defs: &Vec<Vec<Definiton>>,
    coords_map: &mut Vec<Option<Coords>>,
    loc: LocId,
) -> Option<Coords> {
    if let Some(coords) = coords_map[loc.0 as usize] {
        return Some(coords);
    }

    let compute = |&def| match def {
        Definiton::Coords(coords) => Some(coords),
        Definiton::Offset((dx, dy), from) => {
            let (x, y) = find_coords(defs, coords_map, from)?;
            Some((x + dx, y + dy))
        }
        Definiton::Between(loc1, loc2) => {
            let (x1, y1) = find_coords(defs, coords_map, loc1)?;
            let (x2, y2) = find_coords(defs, coords_map, loc2)?;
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
    find_coords(&defs, &mut coords_map, shovel).unwrap()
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
