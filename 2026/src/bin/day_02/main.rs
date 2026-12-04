use std::collections::HashMap;

use aoc_2026::{Error, print_output, read_input};

type DistanceMap = HashMap<char, i32>;

fn dist_to_next(distance_map: &DistanceMap, current: char, next: char) -> Result<i32, Error> {
    let dist = distance_map.get(&next).ok_or("failed to get")?
        - distance_map.get(&current).ok_or("failed to get")?;
    Ok(if dist <= 0 { dist + 6 } else { dist })
}

fn part_1(distance_map: &DistanceMap, instructions: &String) -> Result<i32, Error> {
    let mut current = 'r';
    let mut distance = 0;

    for c in instructions.chars() {
        distance += dist_to_next(distance_map, current, c)?;
        current = c;
    }

    Ok(distance)
}

fn part_2(distance_map: &DistanceMap, instructions: String) -> Result<i32, Error> {
    let mut counter = HashMap::new();
    let mut distance = 0;
    for c in instructions.chars() {
        *counter.entry(c).or_insert(0) += 1;
    }

    let mut current = 'r';
    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = counter.remove(&c).unwrap_or_default();
        if count == 0 {
            continue;
        }
        // dbg!(format!(
        //     "going from {current} to {c} then using another {count} - 1"
        // ));
        distance += dist_to_next(distance_map, current, c)?;
        distance += 6 * (count - 1);
        current = c;
    }

    dbg!(counter);
    Ok(distance)
}

fn main() -> Result<(), Error> {
    let dist = vec![
        ('r', 0i32),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]
    .into_iter()
    .collect::<HashMap<_, _>>();
    let input = read_input("02")?.next().transpose()?.unwrap_or_default();

    print_output!(part_1(&dist, &input)?, part_2(&dist, input)?);
    Ok(())
}
