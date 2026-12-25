use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day12;

impl fmt::Display for Day12 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 12th")
    }
}

impl Day for Day12 {}
