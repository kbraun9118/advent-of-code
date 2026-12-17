use std::collections::HashSet;

use aoc_2026::{Coord, Error, LineBufferToVec, print_output, read_input};

fn part_1(coords: &HashSet<Coord<usize>>, max_x: usize, max_y: usize) -> usize {
    let mut count = 0;
    for Coord { x, y } in coords.iter() {
        let (mut right_x, mut down_y) = (*x + 1, *y + 1);
        while right_x < max_x && down_y < max_y {
            if coords.contains(&Coord {
                x: right_x,
                y: down_y,
            }) && coords.contains(&Coord { x: *x, y: down_y })
                && coords.contains(&Coord { x: right_x, y: *y })
            {
                count += 1;
            }
            right_x += 1;
            down_y += 1;
        }
    }
    count
}

fn rotations(Coord { x, y }: Coord<usize>, diff: usize) -> Vec<Vec<Coord<usize>>> {
    let mut rotations_vec = Vec::new();

    for i in 0..diff {
        let mut rotation = Vec::new();
        rotation.push(Coord { x: x + i, y: y });
        rotation.push(Coord {
            x: x + diff,
            y: y + i,
        });
        rotation.push(Coord {
            x: x + diff - i,
            y: y + diff,
        });
        rotation.push(Coord {
            x: x,
            y: y + diff - i,
        });
        rotations_vec.push(rotation);
    }

    rotations_vec
}

fn part_2(coords: &HashSet<Coord<usize>>, max_x: usize, max_y: usize) -> usize {
    let mut count = 0;
    for i in 0..max_x {
        for j in 0..max_y {
            let mut diff = 1;
            while i + diff < max_x && j + diff < max_y {
                for rotation in rotations(Coord { x: i, y: j }, diff) {
                    if rotation.iter().all(|r| coords.contains(r)) {
                        count += 1;
                    }
                }
                diff += 1;
            }
        }
    }
    count
}

fn main() -> Result<(), Error> {
    let input = read_input("03").to_vec()?;

    let coords = input
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .filter_map(move |(x, c)| (c == '#').then(|| (x, y).into()))
        })
        .collect::<HashSet<Coord<usize>>>();

    let max_y = input.len();
    let max_x = input[0].len();

    print_output!(part_1(&coords, max_x, max_y), part_2(&coords, max_x, max_y));

    Ok(())
}
