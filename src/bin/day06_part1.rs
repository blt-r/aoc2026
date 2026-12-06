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

fn main() {
    let input = std::fs::read_to_string("inputs/day06").unwrap();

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

    println!("{}", corner + 1)
}
