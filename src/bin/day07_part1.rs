use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq, Default, Hash, Clone, Copy)]
struct LocName(u64);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct LocId(u16);

#[derive(Debug, Clone, Copy)]
enum Definiton {
    Coords((i32, i32)),
    Offset((i32, i32), LocId),
    Between(LocId, LocId),
}

const SHOVEL: LocName = LocName(u64::from_ne_bytes(*b"SHOVEL\0\0"));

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

fn parse_coords(input: &mut &str) -> Option<(i32, i32)> {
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

    fn len(&self) -> usize {
        self.table.len()
    }
}

fn parse_def(input: &mut &str, syms: &mut SymbolTable) -> Option<(bool, LocId, Definiton)> {
    let lhs_name = parse_loc(input)?;
    let lhs = syms.get_id(lhs_name);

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

    Some((lhs_name == SHOVEL, lhs, def))
}

fn parse_instructions(input: &str) -> Option<(LocId, Vec<Option<Definiton>>)> {
    let mut syms = SymbolTable::default();
    let mut instructions = Vec::<Option<Definiton>>::new();
    let mut shovel_id = None;
    let mut input = input;

    while !input.is_empty() {
        let (is_shovel, lhs, def) = parse_def(&mut input, &mut syms)?;
        if is_shovel {
            shovel_id = Some(lhs);
        }
        instructions.resize(std::cmp::max(instructions.len(), syms.len()), None);
        instructions[lhs.0 as usize] = Some(def);
    }

    Some((shovel_id?, instructions))
}

fn find_coords(
    defs: &mut Vec<Option<Definiton>>,
    coords_map: &mut Vec<Option<(i32, i32)>>,
    loc: LocId,
) -> (i32, i32) {
    if let Some(coords) = coords_map[loc.0 as usize] {
        return coords;
    }

    let coords = match defs[loc.0 as usize].unwrap() {
        Definiton::Coords(coords) => coords,
        Definiton::Offset((dx, dy), from) => {
            let (x, y) = find_coords(defs, coords_map, from);
            (x + dx, y + dy)
        }
        Definiton::Between(loc1, loc2) => {
            let (x1, y1) = find_coords(defs, coords_map, loc1);
            let (x2, y2) = find_coords(defs, coords_map, loc2);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    };

    coords_map[loc.0 as usize] = Some(coords);
    coords
}

fn main() {
    let input = std::fs::read_to_string("inputs/day07").unwrap();

    let (shovel, mut defs) = parse_instructions(&input).unwrap();
    let mut coords_map: Vec<Option<(i32, i32)>> = vec![None; defs.len()];
    let (x, y) = find_coords(&mut defs, &mut coords_map, shovel);

    println!("{},{}", x, y);
}
