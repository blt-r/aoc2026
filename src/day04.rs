fn can_print_in_k(barcode: &[u8], k: usize) -> bool {
    for i in 0..k {
        let mut locked = b'?';
        for &color in barcode.iter().skip(i).step_by(k) {
            match () {
                _ if color == b'?' || locked == color => (),
                _ if locked == b'?' => locked = color,
                _ => return false,
            }
        }
    }

    true
}

fn shortest_squence(barcode: &[u8]) -> usize {
    (1..barcode.len())
        .find(|&k| can_print_in_k(barcode, k))
        .unwrap_or(barcode.len())
}

pub fn solve_part1(input: String) -> usize {
    let answer = input
        .as_bytes()
        .split(|&c| c == b'\n')
        .map(shortest_squence)
        .sum::<usize>();

    answer
}

pub fn solve_part2(input: String) -> usize {
    let barcode = input.bytes().filter(|&c| c != b'\n').collect::<Vec<_>>();
    shortest_squence(&barcode)
}

#[test]
fn example() {
    assert_eq!(shortest_squence(b"rgbrgbrgbr"), 3);
    assert_eq!(shortest_squence(b"?rv"), 2);
    assert_eq!(shortest_squence(b"o??v???y"), 5);
    assert_eq!(shortest_squence(b"??bg?v??"), 4);
    assert_eq!(shortest_squence(b"??b?????"), 1);
    assert_eq!(shortest_squence(b"???"), 1);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day04").unwrap();
    assert_eq!(solve_part1(input), 7823);
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day04").unwrap();
    assert_eq!(solve_part2(input), 1803);
}
