fn main() -> anyhow::Result<()> {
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

    let input = std::fs::read_to_string("inputs/01")?;
    let mut counts = vec![0_usize; 1000];

    for id in input.split_terminator('\n') {
        let id: usize = id.parse()?;
        counts[id] += 1;
    }

    for id in 0..counts.len() {
        if counts[id] != 0 {
            insert_common(id, counts[id]);
        }
    }

    println!(
        "Product of three most common IDs: {}",
        most_common[0].0 * most_common[1].0 * most_common[2].0
    );

    Ok(())
}
