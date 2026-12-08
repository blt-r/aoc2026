fn make_buf(seed: &str, start: usize, length: usize) -> Vec<u8> {
    let mut buf = Vec::with_capacity(start - 1 + length);

    buf.extend_from_slice(seed.as_bytes());

    for n in 1.. {
        for i in ((n - 1)..(n - 1 + n)).rev() {
            buf.push(buf[i]);
            if buf.len() == start - 1 + length {
                return buf;
            }
        }
    }
    unreachable!()
}

pub fn solve_naive(seed: &str, start: usize, length: usize) -> String {
    let buf = make_buf(seed, start, length);

    std::str::from_utf8(&buf[(start - 1)..][..length])
        .unwrap()
        .to_owned()
}

fn solve_for_char(s: u64, k: u64) -> u64 {
    if k < s {
        return k;
    }

    let length_before_step = |n: u64| s + n * (n - 1) / 2;
    let produced_by_step = |k: u64| match k < s {
        true => 0,
        false => ((8 * (k - s) + 1).isqrt() + 1) / 2,
    };

    let n = produced_by_step(k);

    // range produced at step n is (p1..p1 + n)
    let p1 = length_before_step(n);

    let k_prev = (n - 1) + ((p1 + n) - 1 - k);

    solve_for_char(s, k_prev)
}

pub fn solve(seed: &str, start: u64, length: u64) -> String {
    let s = seed.len() as u64;

    let result = (start - 1..start - 1 + length)
        .map(|k| solve_for_char(s, k as u64))
        .map(|k| seed.as_bytes()[k as usize])
        .collect::<Vec<u8>>();

    String::from_utf8(result).unwrap()
}

pub const ADD_TO_START: u64 = 100000000000000;

#[test]
fn part1_example() {
    let seed = "abcde";
    let password_start = 60;
    let password_length = 8;

    let result = solve_naive(seed, password_start, password_length);

    assert_eq!(result, "dceacbed");
}

#[test]
fn part1() {
    let seed = "njdpgsrw";
    let password_start = 1342;
    let password_length = 16;

    let result = solve_naive(seed, password_start, password_length);

    assert_eq!(result, "sgpnwrsgjdgpdrsg");
}

#[test]
fn part2_example() {
    let seed = "abcde";
    let password_start = 60;
    let password_length = 8;

    let result = solve(seed, password_start, password_length);

    assert_eq!(result, "dceacbed");
}

#[test]
fn part2_example_large() {
    let seed = "abcde";
    let password_start = 60 + ADD_TO_START;
    let password_length = 8;

    let result = solve(seed, password_start, password_length);

    assert_eq!(result, "edebcaac");
}

#[test]
fn part2() {
    let seed = "njdpgsrw";
    let password_start = 1342 + ADD_TO_START;
    let password_length = 16;

    let result = solve(seed, password_start, password_length);

    assert_eq!(result, "wrrdpgjdnwgsgjdn");
}
