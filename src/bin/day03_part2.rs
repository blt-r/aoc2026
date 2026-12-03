fn main() {
    let is_tree = |byte| match byte {
        b'.' => false,
        b'#' => true,
        _ => unreachable!(),
    };

    let forest = std::fs::read_to_string("./inputs/day03")
        .unwrap()
        .split_terminator('\n')
        .map(|row| row.bytes().map(is_tree).collect::<Vec<bool>>())
        .collect::<Vec<Vec<bool>>>();

    let n = forest.len() as isize;

    let is_square = |x1: isize, y1: isize, x2: isize, y2: isize| {
        let x3 = x2 - (y1 - y2);
        let y3 = y2 + (x1 - x2);

        let x4 = x1 + (y2 - y1);
        let y4 = y1 - (x2 - x1);

        if !(x3 < n && y3 < n && x4 < n && y4 < n && x3 >= 0 && y3 >= 0 && x4 >= 0 && y4 >= 0) {
            return false;
        }

        let square = forest[x1 as usize][y1 as usize]
            && forest[x2 as usize][y2 as usize]
            && forest[x3 as usize][y3 as usize]
            && forest[x4 as usize][y4 as usize];

        square
    };

    let mut squares = 0;
    for (x1, y1) in (0..n).flat_map(|x| (0..n).map(move |y| (x, y))) {
        for (x2, y2) in (x1..n).flat_map(|x| ((y1 + 1)..n).map(move |y| (x, y))) {
            if is_square(x1, y1, x2, y2) {
                squares += 1;
            }
        }
    }

    println!("{}", squares)
}
