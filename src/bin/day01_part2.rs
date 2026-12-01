fn main() -> anyhow::Result<()> {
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

    let input = std::fs::read_to_string("inputs/01")?;
    let mut counts = vec![0_usize; 1000];

    for id in input.split_terminator('\n') {
        let id: usize = id.parse()?;
        counts[id] += 1;
    }

    for id in 0..counts.len() {
        if counts[id] != 0 {
            insert_uncommon(id, counts[id])
        }
    }

    println!(
        "Product of three least common IDs: {}",
        least_common[0].0 * least_common[1].0 * least_common[2].0
    );

    Ok(())
}
