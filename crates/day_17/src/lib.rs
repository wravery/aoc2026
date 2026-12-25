use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day17;

impl fmt::Display for Day17 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 17th")
    }
}

impl Day for Day17 {}
