use std::fmt::Display;
use thiserror::*;

#[derive(Error, Clone, Debug)]
pub enum Error {
    #[error("Part 1 not yet implemented!")]
    TodoPart1,
    #[error("Part 2 not yet implemented!")]
    TodoPart2,
    #[error("Error solving Part 1: {0}")]
    Part1Error(String),
    #[error("Error solving Part 2: {0}")]
    Part2Error(String),
}

pub type Result<T> = std::result::Result<T, Error>;

pub trait Day: Display {
    fn part_1(&self, _input: &str) -> Result<String> {
        Err(Error::TodoPart1)
    }

    fn part_2(&self, _input: &str) -> Result<String> {
        Err(Error::TodoPart2)
    }
}
