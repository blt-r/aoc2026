fn main() {
    let can_print_in_k = |barcode: &[u8], k: usize| {
        for i in 0..k {
            let mut locked = None;
            for &color in barcode.iter().skip(i).step_by(k) {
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

    let shortest_squence = |barcode: &[u8]| {
        (1..barcode.len())
            .find(|&k| can_print_in_k(barcode, k))
            .unwrap_or(barcode.len())
    };

    let barcode: Vec<u8> = std::fs::read("./inputs/day04")
        .unwrap()
        .into_iter()
        .filter(|&c| c != b'\n')
        .collect();

    println!("{}", shortest_squence(&barcode));
}
