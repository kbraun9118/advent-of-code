use std::collections::HashMap;

use aoc_2026::{Error, print_output, read_input};

fn main() -> Result<(), Error> {
    let mut counter = HashMap::new();
    for line in read_input("01")? {
        let entry = line?.parse::<u64>()?;
        *counter.entry(entry).or_insert(0) += 1;
    }

    let mut entries = counter.iter().collect::<Vec<_>>();
    entries.sort_by_key(|(_, v)| -**v);

    let part_1 = entries.iter().take(3).rfold(1, |acc, (k, _)| acc * **k);
    let part_2 = entries
        .iter()
        .rev()
        .take(3)
        .rfold(1, |acc, (k, _)| acc * **k);

    print_output!(part_1, part_2);
    Ok(())
}
