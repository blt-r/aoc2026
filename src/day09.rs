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

pub fn solve_part1(input: String) -> Vec<Vec<u8>> {
    let mut board = input
        .split_terminator('\n')
        .map(|row| row.as_bytes().to_vec())
        .collect::<Vec<Vec<u8>>>();

    let (n, m) = (board.len(), board[0].len());

    loop {
        let mut made_progress = false;

        for (i, j) in (0..n).flat_map(|i| (0..m).map(move |j| (i, j))) {
            if let Some(wire) = try_assign(&board, i, j) {
                board[i][j] = wire;
                made_progress = true;
            }
        }

        if !made_progress {
            break;
        }
    }

    board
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

    let answer = solve_part1(input.to_owned());
    let cost = compute_cost(&answer);

    let board = String::from_utf8(answer.join(&b'\n')).unwrap();

    assert_eq!(board, expected);
    assert_eq!(cost, 1853455);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day09").unwrap();
    let answer = solve_part1(input);
    let cost = compute_cost(&answer);

    assert_eq!(cost, 7968858132);
}
