use aoc_2026::{Error, print_output, read_example};

fn main() -> Result<(), Error> {
    let input = read_example("02")?.next().transpose()?.unwrap_or_default();

    print_output!(input);
    Ok(())
}
