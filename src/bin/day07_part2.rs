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
}

fn parse_def(input: &mut &str, syms: &mut SymbolTable) -> Option<(LocId, Definiton)> {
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

fn parse_instructions(input: &str) -> Option<(Vec<SearchState>, Vec<Vec<Relation>>, SymbolTable)> {
    let mut coords_map = Vec::<SearchState>::new();
    let mut graph = Vec::<Vec<Relation>>::new();
    let mut syms = SymbolTable::default();

    let mut input = input;

    while !input.is_empty() {
        let (id, def) = parse_def(&mut input, &mut syms)?;

        match def {
            Definiton::Coords(coords) => {
                *get_elem(&mut coords_map, id) = SearchState::Found(coords)
            }
            Definiton::Offset(coords, from) => {
                let neg_coords = (-coords.0, -coords.1);
                get_elem(&mut graph, id).push(Relation::Offset(coords, from));
                get_elem(&mut graph, from).push(Relation::Offset(neg_coords, id));
            }
            Definiton::Between(loc1, loc2) => {
                get_elem(&mut graph, id).push(Relation::Between(loc1, loc2));
                get_elem(&mut graph, loc1).push(Relation::Reflected(id, loc2));
                get_elem(&mut graph, loc2).push(Relation::Reflected(id, loc1));
            }
        }
    }

    get_elem(&mut coords_map, LocId(syms.table.len() as u16 - 1));
    get_elem(&mut graph, LocId(syms.table.len() as u16 - 1));

    Some((coords_map, graph, syms))
}

#[derive(Debug, Clone, Copy)]
enum Relation {
    Offset((i32, i32), LocId),
    Between(LocId, LocId),
    Reflected(LocId, LocId),
}

#[derive(Debug, Clone, Copy)]
enum SearchState {
    None,
    Searching,
    Found((i32, i32)),
}

impl Default for SearchState {
    fn default() -> Self {
        SearchState::None
    }
}

fn find_coords(
    coords_map: &mut [SearchState],
    graph: &[Vec<Relation>],
    id: LocId,
) -> Option<(i32, i32)> {
    dbg!(id);
    match coords_map[id.0 as usize] {
        SearchState::None => coords_map[id.0 as usize] = SearchState::Searching,
        SearchState::Found(coords) => return Some(coords),
        SearchState::Searching => return None,
    }

    let mut found = None;

    for &relation in &graph[id.0 as usize] {
        match relation {
            Relation::Offset((dx, dy), loc) => {
                let Some((x, y)) = find_coords(coords_map, graph, loc) else {
                    continue;
                };
                found = Some((x + dx, y + dy));
                break;
            }
            Relation::Between(loc1, loc2) => {
                let Some((x1, y1)) = find_coords(coords_map, graph, loc1) else {
                    continue;
                };
                let Some((x2, y2)) = find_coords(coords_map, graph, loc2) else {
                    continue;
                };
                found = Some(((x1 + x2) / 2, (y1 + y2) / 2));
                break;
            }
            Relation::Reflected(midpoint, p) => {
                let Some((mx, my)) = find_coords(coords_map, graph, midpoint) else {
                    continue;
                };
                let Some((px, py)) = find_coords(coords_map, graph, p) else {
                    continue;
                };
                found = Some((mx * 2 - px, my * 2 - py));
                break;
            }
        }
    }

    coords_map[id.0 as usize] = match found {
        Some(found) => SearchState::Found(found),
        None => SearchState::None,
    };

    found
}

fn main() {
    let input = std::fs::read_to_string("inputs/day07").unwrap();
    let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
X is between F and C
F is at 9960,13817
D is between E and B";

    let (mut coords_map, graph, syms) = parse_instructions(&input).unwrap();
    let giant_x = *syms.table.get(&GIANT_X).unwrap();
    let (x, y) = find_coords(&mut coords_map, &graph, giant_x).unwrap();

    println!("{},{}", x, y);
}
