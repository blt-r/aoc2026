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

    let squares = (1..n).map(count_k_squares).sum::<usize>();

    println!("{}", squares)
}
