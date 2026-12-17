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

pub trait LineBufferToVec {
    fn to_vec(self) -> Result<Vec<String>, Error>;
}

impl LineBufferToVec for Result<Lines<BufReader<File>>, Error> {
    fn to_vec(self) -> Result<Vec<String>, Error> {
        Ok(self?.collect::<Result<Vec<_>, _>>()?)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct Coord<T> {
    pub x: T,
    pub y: T,
}

impl<T> From<(T, T)> for Coord<T> {
    fn from(value: (T, T)) -> Self {
        Coord {
            x: value.0,
            y: value.1,
        }
    }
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
