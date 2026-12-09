#[derive(Debug, Clone, Copy)]
enum Neighbour {
    Conn,
    Wall,
    Free,
}

use Neighbour::*;

// top - left - bottom - right (clockwise/css order)
fn neighbours(board: &[Vec<u8>], i: usize, j: usize) -> [Neighbour; 4] {
    let (i, j) = (i as isize, j as isize);

    let get = |i: isize, j: isize| {
        board
            .get(i as usize)
            .and_then(|row| row.get(j as usize).copied())
            .unwrap_or(b'#')
    };

    let top = match get(i - 1, j) {
        b'7' | b'F' | b'|' => Conn,
        b'J' | b'L' | b'-' | b'#' => Wall,
        b'.' => Free,
        _ => panic!(),
    };

    let right = match get(i, j + 1) {
        b'7' | b'J' | b'-' => Conn,
        b'F' | b'L' | b'|' | b'#' => Wall,
        b'.' => Free,
        _ => panic!(),
    };

    let bottom = match get(i + 1, j) {
        b'L' | b'J' | b'|' => Conn,
        b'F' | b'7' | b'-' | b'#' => Wall,
        b'.' => Free,
        _ => panic!(),
    };

    let left = match get(i, j - 1) {
        b'L' | b'F' | b'-' => Conn,
        b'J' | b'7' | b'|' | b'#' => Wall,
        b'.' => Free,
        _ => panic!(),
    };

    [top, right, bottom, left]
}

fn try_assign(board: &[Vec<u8>], i: usize, j: usize) -> Option<u8> {
    if board[i][j] != b'.' {
        return None;
    }

    let nbs = neighbours(board, i, j);

    // assume there are no cells that are impossible to connect
    match nbs {
        [Conn, Conn, _, _] => Some(b'L'),
        [Conn, _, Conn, _] => Some(b'|'),
        [Conn, _, _, Conn] => Some(b'J'),
        [_, Conn, Conn, _] => Some(b'F'),
        [_, Conn, _, Conn] => Some(b'-'),
        [_, _, Conn, Conn] => Some(b'7'),

        [Wall, Wall, _, _] => Some(b'7'),
        [Wall, _, Wall, _] => Some(b'-'),
        [Wall, _, _, Wall] => Some(b'F'),
        [_, Wall, Wall, _] => Some(b'J'),
        [_, Wall, _, Wall] => Some(b'|'),
        [_, _, Wall, Wall] => Some(b'L'),

        _ => None,
    }
}

pub fn parse_board(input: &str) -> Vec<Vec<u8>> {
    input
        .split_terminator('\n')
        .map(|row| row.as_bytes().to_vec())
        .collect::<Vec<Vec<u8>>>()
}

pub fn solve_part1(board: &mut [Vec<u8>]) {
    loop {
        let mut made_progress = false;

        for i in 0..board.len() {
            for j in 0..board[0].len() {
                if let Some(wire) = try_assign(&board, i, j) {
                    board[i][j] = wire;
                    made_progress = true;
                }
            }
        }

        if !made_progress {
            break;
        }
    }
}

// like solve_part1, but keep track of the assigned cells
fn eliminate_singles(board: &mut [Vec<u8>], backlog: &mut Vec<(usize, usize)>) {
    loop {
        let mut made_progress = false;

        for i in 0..board.len() {
            for j in 0..board[0].len() {
                if let Some(wire) = try_assign(&board, i, j) {
                    board[i][j] = wire;
                    backlog.push((i, j));
                    made_progress = true;
                }
            }
        }

        if !made_progress {
            break;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Solved,
    Invalid,
    Indeterminate,
}

fn check_cycles(board: &[Vec<u8>]) -> Status {
    use union_find::UnionFind;

    let mut uf =
        union_find::QuickFindUf::<union_find::UnionBySize>::new(board.len() * board[0].len());
    let idx = |i: usize, j: usize| i * board[0].len() + j;

    let mut cycles: usize = 0;
    let mut unknowns: usize = 0;
    let mut walls: usize = 0;
    let mut sets = board.len() * board[0].len();

    for i in 0..board.len() {
        for j in 0..board[0].len() {
            match board[i][j] {
                b'.' => {
                    unknowns += 1;
                    continue;
                }
                b'#' => {
                    walls += 1;
                    continue;
                }
                b'|' | b'L' => {
                    if board[i - 1][j] != b'.' {
                        uf.union(idx(i, j), idx(i - 1, j));
                        sets -= 1;
                    }
                }
                b'-' | b'7' => {
                    if board[i][j - 1] != b'.' {
                        uf.union(idx(i, j), idx(i, j - 1));
                        sets -= 1;
                    }
                }
                b'J' => {
                    if uf.find(idx(i - 1, j)) == uf.find(idx(i, j - 1)) {
                        uf.union(idx(i, j), idx(i - 1, j));
                        cycles += 1;
                        sets -= 1;
                        continue;
                    }
                    if board[i - 1][j] != b'.' {
                        uf.union(idx(i, j), idx(i - 1, j));
                        sets -= 1;
                    }
                    if board[i][j - 1] != b'.' {
                        uf.union(idx(i, j), idx(i, j - 1));
                        sets -= 1;
                    }
                }
                b'F' => (),
                _ => panic!(),
            };
        }
    }

    let pieces = sets - unknowns - walls;

    match () {
        _ if cycles == 1 && pieces == 1 && unknowns == 0 => Status::Solved,
        _ if unknowns == 0 => Status::Invalid,
        _ if cycles == 1 && unknowns >= 1 => Status::Invalid,
        _ if cycles == 1 && pieces > 1 => Status::Invalid,
        _ if cycles > 1 => Status::Invalid,
        _ => Status::Indeterminate,
    }
}

fn possible_tiles(board: &[Vec<u8>], i: usize, j: usize) -> impl Iterator<Item = u8> + 'static {
    let nbs = neighbours(board, i, j);
    let values = [
        (
            b'-',
            matches!(nbs, [Wall | Free, Conn | Free, Wall | Free, Conn | Free]),
        ),
        (
            b'|',
            matches!(nbs, [Conn | Free, Wall | Free, Conn | Free, Wall | Free]),
        ),
        (
            b'L',
            matches!(nbs, [Conn | Free, Conn | Free, Wall | Free, Wall | Free]),
        ),
        (
            b'F',
            matches!(nbs, [Wall | Free, Conn | Free, Conn | Free, Wall | Free]),
        ),
        (
            b'7',
            matches!(nbs, [Wall | Free, Wall | Free, Conn | Free, Conn | Free]),
        ),
        (
            b'J',
            matches!(nbs, [Conn | Free, Wall | Free, Wall | Free, Conn | Free]),
        ),
    ];

    values.into_iter().filter_map(|(tile, p)| p.then_some(tile))
}

fn backtracking(board: &mut [Vec<u8>], backlog: &mut Vec<(usize, usize)>) -> bool {
    for i in 0..board.len() {
        for j in 0..board[0].len() {
            if board[i][j] != b'.' {
                continue;
            }

            for tile in possible_tiles(board, i, j) {
                board[i][j] = tile;
                let before_singles = backlog.len();
                eliminate_singles(board, backlog);

                match check_cycles(board) {
                    Status::Solved => return true,
                    Status::Invalid => {
                        // backtrack
                        board[i][j] = b'.';
                        for (bi, bj) in backlog.drain(before_singles..) {
                            board[bi][bj] = b'.';
                        }
                    }
                    Status::Indeterminate => {
                        if backtracking(board, backlog) {
                            return true;
                        }

                        // backtrack
                        board[i][j] = b'.';
                        for (bi, bj) in backlog.drain(before_singles..) {
                            board[bi][bj] = b'.';
                        }
                    }
                }
            }

            return false;
        }
    }
    true
}

pub fn solve_part2(board: &mut [Vec<u8>]) {
    solve_part1(board);

    let mut backlog = Vec::new();
    backtracking(board, &mut backlog);
}

pub fn compute_cost(board: &[Vec<u8>]) -> u64 {
    let mut cost = 0;
    for i in 0..board.len() {
        for j in 0..board[0].len() {
            let position_factor = 1 + (i as u64) + 1000 * (j as u64);
            let tile_cost = match board[i][j] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };

            cost += position_factor * tile_cost;
        }
    }

    cost
}

pub fn print_board(board: &[Vec<u8>]) -> String {
    String::from_utf8(board.join(&b'\n')).unwrap()
}

#[test]
fn part1_example() {
    let input = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    let expected = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    let mut board = parse_board(input);
    solve_part1(&mut board);

    assert_eq!(print_board(&board), expected);

    let cost = compute_cost(&board);
    assert_eq!(cost, 1853455);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day09").unwrap();
    let mut board = parse_board(&input);
    solve_part1(&mut board);
    let cost = compute_cost(&board);

    assert_eq!(cost, 7968858132);
}

#[test]
fn cycle_detection() {
    assert_eq!(
        check_cycles(&parse_board(
            "\
F-7
|#|
L-J"
        )),
        Status::Solved
    );
    assert_eq!(
        check_cycles(&parse_board(
            "\
F-7
|.|
L-J"
        )),
        Status::Invalid
    );
    assert_eq!(
        check_cycles(&parse_board(
            "\
F7F7
||||
LJLJ"
        )),
        Status::Invalid
    );
    assert_eq!(
        check_cycles(&parse_board(
            "\
F7F7
|||.
LJLJ"
        )),
        Status::Invalid
    );
    assert_eq!(
        check_cycles(&parse_board(
            "\
F7F7
|.|.
LJLJ"
        )),
        Status::Indeterminate
    );
    assert_eq!(
        check_cycles(&parse_board(
            "\
F-7
|FJ
LJ."
        )),
        Status::Invalid
    );
    assert_eq!(
        check_cycles(&parse_board(
            "\
F-7
|FJ
LJ#"
        )),
        Status::Solved
    );
    assert_eq!(
        check_cycles(&parse_board(
            "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"
        )),
        Status::Indeterminate
    );
}

#[test]
fn part2_example1() {
    let input = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
    let expected = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

    let mut board = parse_board(input);
    solve_part2(&mut board);

    assert_eq!(print_board(&board), expected);
}

#[test]
fn part2_example2() {
    let input = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    let expected = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    let mut board = parse_board(input);
    solve_part2(&mut board);

    assert_eq!(print_board(&board), expected);
}

#[test]
/// this one takes about 10 seconds on my laptop
fn part2() {
    let input = std::fs::read_to_string("inputs/day09").unwrap();
    let mut board = parse_board(&input);
    solve_part2(&mut board);
    let cost = compute_cost(&board);

    assert_eq!(cost, 8735546897);
}
