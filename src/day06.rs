#[derive(Debug, Clone, Copy)]
struct Neighbours {
    count: u8,
    ids: [u16; 4],
}

impl Default for Neighbours {
    fn default() -> Self {
        Self {
            count: 0,
            ids: [u16::MAX; 4],
        }
    }
}

fn parse_graph(input: &str) -> Vec<Neighbours> {
    let edges = input.split_terminator('\n').map(|line| {
        let (id, neighbours) = line.split_once('-').unwrap();
        let id: usize = id.parse().unwrap();
        let neighbours = neighbours.split(',').map(|n| n.parse::<usize>().unwrap());
        (id, neighbours)
    });

    let max_idx = edges
        .clone()
        .flat_map(|(id, neighbours)| std::iter::chain([id], neighbours))
        .max()
        .unwrap();

    let mut graph: Vec<Neighbours> = vec![Neighbours::default(); max_idx];

    for (id, edges) in edges {
        for edge in edges {
            let count = graph[id - 1].count as usize;
            graph[id - 1].ids[count] = (edge - 1) as u16;
            graph[id - 1].count += 1;

            let count = graph[edge - 1].count as usize;
            graph[edge - 1].ids[count] = (id - 1) as u16;
            graph[edge - 1].count += 1;
        }
    }

    graph
}

pub fn solve_part1(input: String) -> u16 {
    let graph = parse_graph(&input);

    let lights = graph.len() - graph.iter().filter(|n| n.count == 0).count();
    let n = lights.isqrt();

    let mut corner = graph.iter().position(|nb| nb.count == 2).unwrap() as u16;
    let mut top_friend = u16::MAX;
    let mut left_friend = u16::MAX;

    for _ in 0..(n / 2) {
        let bottom_friend = graph[corner as usize]
            .ids
            .into_iter()
            .find(|&id| id != top_friend && id != left_friend)
            .unwrap();

        let right_friend = graph[corner as usize]
            .ids
            .into_iter()
            .find(|&id| id != top_friend && id != left_friend && id != bottom_friend)
            .unwrap();

        let new_corner = graph
            .iter()
            .enumerate()
            .position(|(id, nb)| {
                id as u16 != corner
                    && nb.ids.contains(&bottom_friend)
                    && nb.ids.contains(&right_friend)
            })
            .unwrap() as u16;

        (corner, top_friend, left_friend) = (new_corner, right_friend, bottom_friend)
    }

    corner + 1
}

fn restore_grid(graph: &[Neighbours], n: usize) -> Vec<Vec<u16>> {
    let mut grid = vec![vec![u16::MAX; n]; n];

    let corner1 = graph.iter().position(|nb| nb.count == 2).unwrap() as u16;
    let [bottom, right, ..] = graph[corner1 as usize].ids;

    grid[0][0] = corner1 as u16;
    grid[1][0] = bottom;
    grid[0][1] = right;

    for x in 2..(n - 1) {
        let prev = grid[0][x - 2];
        let edge = grid[0][x - 1];
        let next = graph[edge as usize]
            .ids
            .into_iter()
            .find(|&id| graph[id as usize].count == 3 && id != prev)
            .unwrap();
        grid[0][x] = next;
    }
    for y in 2..(n - 1) {
        let prev = grid[y - 2][0];
        let edge = grid[y - 1][0];
        let next = graph[edge as usize]
            .ids
            .into_iter()
            .find(|&id| graph[id as usize].count == 3 && id != prev)
            .unwrap();
        grid[y][0] = next;
    }

    let corner2 = graph[grid[0][n - 2] as usize]
        .ids
        .into_iter()
        .find(|&nb| graph[nb as usize].count == 2 && nb != corner1)
        .unwrap();
    grid[0][n - 1] = corner2;

    let corner3 = graph[grid[n - 2][0] as usize]
        .ids
        .into_iter()
        .find(|&nb| graph[nb as usize].count == 2 && nb != corner1)
        .unwrap();
    grid[n - 1][0] = corner3;

    for x in 1..n {
        for y in 1..n {
            let top_left = grid[y - 1][x - 1];
            let top = grid[y - 1][x];
            let left = grid[y][x - 1];

            let current = graph[left as usize]
                .ids
                .into_iter()
                .find(|&id| graph[top as usize].ids.contains(&id) && id != top_left)
                .unwrap();

            grid[y][x] = current;
        }
    }

    grid
}

fn _print_grid(grid: &[Vec<u16>], sym: fn(usize, (usize, usize)) -> (usize, usize)) {
    let m = grid.len() - 1;

    for y in 0..m {
        for x in 0..m {
            let (x, y) = sym(m, (x, y));
            let cell = grid[y][x];

            if cell == u16::MAX {
                print!("  ---")
            } else if [1, 2, 3, 2026].contains(&(cell + 1)) {
                print!("{:>5}", cell + 1);
            } else {
                print!("   []")
            }
        }
        println!();
    }
}

pub fn solve_part2(input: String) -> (i32, i32) {
    let graph = parse_graph(&input);

    let lights = graph.len() - graph.iter().filter(|n| n.count == 0).count();
    let n = lights.isqrt();
    let grid = restore_grid(&graph, n);

    // sym(n - 1, x, y) -> (x, y)
    let symmetries: [fn(usize, (usize, usize)) -> (usize, usize); 8] = [
        |_, (x, y)| (x, y),         // identity
        |m, (x, y)| (x, m - y),     // flip vertically
        |m, (x, y)| (m - x, y),     // flip horizontally
        |_, (x, y)| (y, x),         // flip around main diagonal
        |m, (x, y)| (m - y, m - x), // flip around secondary diagonal
        |m, (x, y)| (y, m - x),     // 90deg
        |m, (x, y)| (m - y, x),     // -90deg
        |m, (x, y)| (m - x, m - y), // 180deg (flip both ways)
    ];
    let points = (0..n).flat_map(|x| (0..n).map(move |y| (x, y)));
    let find_point = |id| points.clone().find(|&(x, y)| grid[y][x] + 1 == id).unwrap();

    let trans_p1 = (47, 30);
    let trans_p2 = (29, 59);
    let trans_p3 = (56, 35);
    let d12 = (trans_p1.0 - trans_p2.0, trans_p1.1 - trans_p1.1);
    let d23 = (trans_p2.0 - trans_p3.0, trans_p2.1 - trans_p3.1);
    let d31 = (trans_p3.0 - trans_p1.0, trans_p3.1 - trans_p1.1);
    let p1 = find_point(1);
    let p2 = find_point(2);
    let p3 = find_point(3);
    let p2026 = find_point(2026);

    let correct_sym = symmetries
        .into_iter()
        .find(|sym| {
            let p1_s = sym(n - 1, p1);
            let p2_s = sym(n - 1, p2);
            let p3_s = sym(n - 1, p3);

            let d12_s = (p1_s.0 as i32 - p2_s.0 as i32, p1_s.1 as i32 - p1_s.1 as i32);
            let d23_s = (p2_s.0 as i32 - p3_s.0 as i32, p2_s.1 as i32 - p3_s.1 as i32);
            let d31_s = (p3_s.0 as i32 - p1_s.0 as i32, p3_s.1 as i32 - p1_s.1 as i32);

            d12_s == d12 && d23_s == d23 && d31_s == d31
        })
        .unwrap();

    let p1_s = correct_sym(n - 1, p1);
    let p2026_s = correct_sym(n - 1, p2026);

    let trans_p2026 = (
        trans_p1.0 + (p2026_s.0 as i32 - p1_s.0 as i32),
        trans_p1.1 + (p2026_s.1 as i32 - p1_s.1 as i32),
    );

    trans_p2026
}

#[test]
fn part1_example() {
    let input = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    assert_eq!(solve_part1(input.to_owned()), 6);
}

#[test]
fn part1() {
    let input = std::fs::read_to_string("inputs/day06").unwrap();
    assert_eq!(solve_part1(input), 987);
}

#[test]
fn part2() {
    let input = std::fs::read_to_string("inputs/day06").unwrap();
    assert_eq!(solve_part2(input), (31, 53));
}
