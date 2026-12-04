use std::{
    fs::File,
    io::{BufRead, BufReader, Lines},
};

pub type Error = Box<dyn std::error::Error>;

pub fn read_example(day: &str) -> Result<Lines<BufReader<File>>, Error> {
    Ok(BufReader::new(File::open(format!("examples/{day}/input.txt"))?).lines())
}

pub fn read_input(day: &str) -> Result<Lines<BufReader<File>>, Error> {
    Ok(BufReader::new(File::open(format!("../input/2026/{day}/input.txt"))?).lines())
}

#[macro_export]
macro_rules! print_output {
    // One argument
    ($a:expr) => {
        println!("Part 1: {:?}", $a);
    };

    // Two arguments
    ($a:expr, $b:expr) => {
        println!("Part 1: {:?}\nPart 2: {:?}", $a, $b);
    };
}
