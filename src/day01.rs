pub fn solve_part1(input: String) -> usize {
    let mut most_common = [(0, 0); 3];
    let mut insert_common = |id, count| {
        for i in 0..most_common.len() {
            if count > most_common[i].1 {
                most_common[i..].rotate_right(1);
                most_common[i] = (id, count);
                return;
            }
        }
    };

    let mut counts = vec![0_usize; 1000];

    for id in input.split_terminator('\n') {
        let id: usize = id.parse().unwrap();
        counts[id] += 1;
    }

    for id in 0..counts.len() {
        if counts[id] != 0 {
            insert_common(id, counts[id]);
        }
    }

    most_common[0].0 * most_common[1].0 * most_common[2].0
}

pub fn solve_part2(input: String) -> usize {
    let mut least_common = [(0, usize::MAX); 3];
    let mut insert_uncommon = |id, count| {
        for i in 0..least_common.len() {
            if count < least_common[i].1 {
                least_common[i..].rotate_right(1);
                least_common[i] = (id, count);
                return;
            }
        }
    };

    let mut counts = vec![0_usize; 1000];

    for id in input.split_terminator('\n') {
        let id: usize = id.parse().unwrap();
        counts[id] += 1;
    }

    for id in 0..counts.len() {
        if counts[id] != 0 {
            insert_uncommon(id, counts[id])
        }
    }

    least_common[0].0 * least_common[1].0 * least_common[2].0
}

#[test]
fn part1_example() {
    let input =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
    let answer = solve_part1(input.to_owned());
    assert_eq!(answer, 186276);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day01").unwrap();
    let answer = solve_part1(input);
    assert_eq!(answer, 239018234);
}

#[test]
fn part2_example() {
    let input =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
    let answer = solve_part2(input.to_owned());
    assert_eq!(answer, 193050);
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day01").unwrap();
    let answer = solve_part2(input);
    assert_eq!(answer, 136246968);
}
