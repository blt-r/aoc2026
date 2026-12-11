use std::{
    cmp::{PartialOrd, Reverse},
    collections::{BinaryHeap, HashMap, VecDeque, hash_map::Entry},
};

pub fn parse_input(input: &str) -> Vec<Vec<Vec<u8>>> {
    input
        .split("\n\n")
        .map(|area| {
            area.split('\n')
                .map(|row| row.as_bytes().to_vec())
                .collect::<Vec<Vec<u8>>>()
        })
        .collect()
}

fn isolate_blocks(area: &[Vec<u8>]) -> Vec<Vec<&[u8]>> {
    let mut blocks = Vec::new();

    let mut start = 0;
    let mut end = 0;

    loop {
        end += 1;
        if end == area[0].len() {
            break;
        }
        if area.iter().all(|row| row[end] == b'#') {
            blocks.push(area.iter().map(|row| &row[start..end + 1]).collect());
            start = end;
        }
    }

    blocks
}

fn pathfind(block: &[&[u8]]) -> usize {
    let (n, m) = (block.len(), block[0].len());
    assert!(block[1][1] == b'@');
    assert!(block[n - 2][m - 2] == b'S');

    let neighbours = |i: usize, j: usize| [(i - 1, j), (i, j + 1), (i + 1, j), (i, j - 1)];
    let h = |i: usize, j: usize| (i.abs_diff(n - 2) + j.abs_diff(m - 2)) as u16;

    let mut g_score = vec![vec![u16::MAX; m]; n];
    g_score[1][1] = 0;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Heapy(usize, usize, u16);
    impl PartialOrd for Heapy {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            PartialOrd::partial_cmp(&Reverse(self.2), &Reverse(other.2))
        }
    }
    impl Ord for Heapy {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            Ord::cmp(&Reverse(self.2), &Reverse(other.2))
        }
    }

    // min-heap by h
    let mut open_set = BinaryHeap::from([Heapy(1, 1, h(1, 1))]);

    while let Some(Heapy(i, j, _)) = open_set.pop() {
        if i == n - 2 && j == m - 2 {
            return g_score[i][j] as usize;
        }

        let current_g = g_score[i][j];

        for (ni, nj) in neighbours(i, j) {
            if block[ni][nj] == b'#' || g_score[ni][nj] < current_g + 1 {
                continue;
            }

            g_score[ni][nj] = current_g + 1;
            open_set.push(Heapy(ni, nj, current_g + 1 + h(ni, nj)));
        }
    }

    panic!()
}

pub fn solve_part1(areas: &[Vec<Vec<u8>>]) -> usize {
    let mut product = 1;
    for area in areas {
        let mut instructions = 0;
        for block in isolate_blocks(area) {
            instructions += pathfind(&block);
        }
        product *= instructions;
    }

    product
}

fn compute_dists(block: &[&[u8]]) -> Vec<Vec<u16>> {
    let (n, m) = (block.len(), block[0].len());
    assert!(block[1][1] == b'@');
    assert!(block[n - 2][m - 2] == b'S');

    let neighbours = |i: usize, j: usize| [(i - 1, j), (i, j + 1), (i + 1, j), (i, j - 1)];

    let mut dists = vec![vec![u16::MAX; m]; n];
    dists[n - 2][m - 2] = 0;

    let mut queue = VecDeque::from([(n - 2, m - 2)]);

    while let Some((i, j)) = queue.pop_back() {
        for (ni, nj) in neighbours(i, j) {
            if block[ni][nj] == b'#' || dists[ni][nj] != u16::MAX {
                continue;
            }
            dists[ni][nj] = dists[i][j] + 1;
            queue.push_back((ni, nj));
        }
    }

    dists
}

fn pathfind_area(area: &[Vec<&[u8]>]) -> usize {
    // each points distance to the goal, the h function
    let dists = area
        .iter()
        .map(|block| compute_dists(block))
        .collect::<Vec<_>>();

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Heapy {
        steps_taken: u16,
        max_dist_to_goal: u16,
        robots: Vec<(i32, i32)>,
    }
    impl PartialOrd for Heapy {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            PartialOrd::partial_cmp(
                &Reverse(self.steps_taken + self.max_dist_to_goal),
                &Reverse(other.steps_taken + other.max_dist_to_goal),
            )
        }
    }
    impl Ord for Heapy {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            Ord::cmp(
                &Reverse(self.steps_taken + self.max_dist_to_goal),
                &Reverse(other.steps_taken + other.max_dist_to_goal),
            )
        }
    }

    let mut open_set = BinaryHeap::from([Heapy {
        steps_taken: 0,
        max_dist_to_goal: dists.iter().map(|block| block[1][1]).max().unwrap(),
        robots: vec![(1, 1); area.len()],
    }]);

    // from a set of robots to steps needed to get there
    let mut g_score = HashMap::<Vec<(i32, i32)>, u16>::new();
    g_score.insert(vec![(1, 1); area.len()], 0);

    while let Some(heapy) = open_set.pop() {
        if heapy.max_dist_to_goal == 0 {
            return heapy.steps_taken as usize;
        }

        for (dy, dx) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
            let steps_taken = heapy.steps_taken + 1;

            let robots = heapy
                .robots
                .iter()
                .zip(area)
                .map(|(&(y, x), block)| {
                    if block[(y + dy) as usize][(x + dx) as usize] == b'#' {
                        (y, x)
                    } else {
                        ((y + dy), (x + dx))
                    }
                })
                .collect::<Vec<(i32, i32)>>();

            match g_score.entry(robots.clone()) {
                Entry::Occupied(entry) if *entry.get() <= steps_taken => {
                    continue;
                }
                Entry::Occupied(mut entry) => drop(entry.insert(steps_taken)),
                Entry::Vacant(entry) => drop(entry.insert(steps_taken)),
            }

            let max_dist_to_goal = robots
                .iter()
                .zip(&dists)
                .map(|(&(y, x), block)| block[y as usize][x as usize])
                .max()
                .unwrap();

            open_set.push(Heapy {
                steps_taken,
                max_dist_to_goal,
                robots,
            });
        }
    }

    panic!()
}

pub fn solve_part2(areas: &[Vec<Vec<u8>>]) -> usize {
    areas
        .iter()
        .map(|area| isolate_blocks(area))
        .map(|blocks| pathfind_area(&blocks))
        .product()
}

#[cfg(test)]
static EXAMPLE_INPUT: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

#[test]
fn part1_example() {
    let areas = parse_input(EXAMPLE_INPUT);
    let answer = solve_part1(&areas);
    assert_eq!(answer, 48384);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day10").unwrap();
    let areas = parse_input(&input);
    let answer = solve_part1(&areas);
    assert_eq!(answer, 26040268800);
}

#[test]
fn part2_example() {
    let areas = parse_input(EXAMPLE_INPUT);

    assert_eq!(pathfind_area(&isolate_blocks(&areas[0])), 21);
    assert_eq!(pathfind_area(&isolate_blocks(&areas[1])), 16);
    assert_eq!(pathfind_area(&isolate_blocks(&areas[2])), 34);
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day10").unwrap();
    let areas = parse_input(&input);
    let answer = solve_part2(&areas);
    assert_eq!(answer, 498387000);
}
