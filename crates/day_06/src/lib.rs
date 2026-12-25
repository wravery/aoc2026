use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day6;

impl fmt::Display for Day6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 6th")
    }
}

impl Day for Day6 {}
