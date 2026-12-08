pub fn solve_part1(input: String) -> usize {
    let is_tree = |byte| match byte {
        b'.' => false,
        b'#' => true,
        _ => panic!(),
    };

    let forest = input
        .split_terminator('\n')
        .map(|row| row.bytes().map(is_tree).collect::<Vec<bool>>())
        .collect::<Vec<Vec<bool>>>();

    let n = forest.len();

    let count_k_squares = |k: usize| -> usize {
        let mut count = 0;

        for i in 0..(n - k) {
            for j in 0..(n - k) {
                if forest[i][j] && forest[i + k][j] && forest[i][j + k] && forest[i + k][j + k] {
                    count += 1
                }
            }
        }

        count
    };

    (1..n).map(count_k_squares).sum::<usize>()
}

pub fn solve_part2(input: String) -> usize {
    let is_tree = |byte| match byte {
        b'.' => false,
        b'#' => true,
        _ => panic!(),
    };

    let forest = input
        .split_terminator('\n')
        .map(|row| row.bytes().map(is_tree).collect::<Vec<bool>>())
        .collect::<Vec<Vec<bool>>>();

    let n = forest.len() as isize;

    let is_square = |x1: isize, y1: isize, x2: isize, y2: isize| {
        let x3 = x2 - (y1 - y2);
        let y3 = y2 + (x1 - x2);

        let x4 = x1 + (y2 - y1);
        let y4 = y1 - (x2 - x1);

        [x3, y3, x4, y4].iter().all(|k| (0..n).contains(k))
            && forest[x1 as usize][y1 as usize]
            && forest[x2 as usize][y2 as usize]
            && forest[x3 as usize][y3 as usize]
            && forest[x4 as usize][y4 as usize]
    };

    let mut squares = 0;

    for (x1, y1) in (0..n).flat_map(|x| (0..n).map(move |y| (x, y))) {
        for (x2, y2) in (x1..n).flat_map(|x| ((y1 + 1)..n).map(move |y| (x, y))) {
            if is_square(x1, y1, x2, y2) {
                squares += 1;
            }
        }
    }

    squares
}

#[test]
fn part1_example() {
    let input = "\
#####
#####
#####
#####
#####";

    assert_eq!(solve_part1(input.to_owned()), 30);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day03").unwrap();
    assert_eq!(solve_part1(input), 394);
}

#[test]
fn part2_example() {
    let input = "\
.#...
....#
.....
#....
...#.";

    assert_eq!(solve_part2(input.to_owned()), 1);

    let input = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    assert_eq!(solve_part2(input.to_owned()), 6);

    let input = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    assert_eq!(solve_part2(input.to_owned()), 5);
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day03").unwrap();
    assert_eq!(solve_part2(input), 1968);
}
