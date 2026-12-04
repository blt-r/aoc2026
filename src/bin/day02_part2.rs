fn main() {
    let color_order = |color| match color {
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        b'r' => 6,
        _ => unreachable!(),
    } as usize;

    let program = std::fs::read("inputs/day02").unwrap();

    let min_color = program.iter().copied().map(color_order).min().unwrap();

    println!("{}", 6 * program.len() - 6 + min_color);
}
