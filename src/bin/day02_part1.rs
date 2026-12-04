fn main() {
    let color_order = |color| match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    } as usize;

    let program = std::fs::read("inputs/day02").unwrap();

    let mut current = 0;
    let mut total_dist = 0;

    for &color in &program {
        let next = color_order(color);
        let dist = match next <= current {
            true => next + 6 - current,
            false => next - current,
        };
        total_dist += dist;
        current = next;
    }

    println!("{}", total_dist);
}
