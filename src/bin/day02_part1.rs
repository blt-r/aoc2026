fn main() {
    let color_order = |color| match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    } as u8;

    let program = std::fs::read("inputs/day02").unwrap();

    let mut current = 0;
    let mut total_dist: usize = 0;

    for &color in &program {
        let next = color_order(color);
        let mut dist = next as i8 - current as i8;
        if dist <= 0 {
            dist += 6;
        }
        total_dist += dist as usize;
        current = next;
    }

    println!("{}", total_dist)
}
