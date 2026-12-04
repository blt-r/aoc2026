fn main() {
    let can_print_in_k = |barcode: &str, k: usize| {
        for i in 0..k {
            let mut locked = None;
            for color in barcode.bytes().skip(i).step_by(k) {
                match locked {
                    _ if color == b'?' => (),
                    None => locked = Some(color),
                    Some(c) if c != color => return false,
                    Some(_) => (),
                }
            }
        }

        true
    };

    let shortest_squence = |barcode: &str| {
        (1..barcode.len())
            .find(|&k| can_print_in_k(barcode, k))
            .unwrap_or(barcode.len())
    };

    let answer = std::fs::read_to_string("./inputs/day04")
        .unwrap()
        .split_terminator('\n')
        .map(shortest_squence)
        .sum::<usize>();

    println!("{}", answer);
}
