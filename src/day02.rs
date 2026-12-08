pub fn solve_part1(program: String) -> usize {
    let color_order = |color| match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!(),
    } as usize;

    let mut current = 0;
    let mut total_dist = 0;

    for &color in program.as_bytes() {
        let next = color_order(color);
        let dist = match next <= current {
            true => next + 6 - current,
            false => next - current,
        };
        total_dist += dist;
        current = next;
    }

    total_dist
}

pub fn solve_part2(program: String) -> usize {
    let color_order = |color| match color {
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        b'r' => 6,
        _ => panic!(),
    } as usize;

    let min_color = program.bytes().map(color_order).min().unwrap();

    6 * program.len() - 6 + min_color
}

#[test]
fn part1_example() {
    assert_eq!(solve_part1("roygbv".to_owned()), 11);
    assert_eq!(solve_part1("vbgyor".to_owned()), 30);
    assert_eq!(solve_part1("vvvvvv".to_owned()), 35);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day02").unwrap();
    let answer = solve_part1(input);
    assert_eq!(answer, 3895);
}

#[test]
fn part2_example() {
    assert_eq!(solve_part2("vrvbvg".to_owned()), 33);
    assert_eq!(solve_part2("groovyyoyo".to_owned()), 55);
    assert_eq!(solve_part2("roygbvroygbvroygbv".to_owned()), 103);
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day02").unwrap();
    let answer = solve_part2(input);
    assert_eq!(answer, 6337);
}
