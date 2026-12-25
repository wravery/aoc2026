use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day9;

impl fmt::Display for Day9 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 9th")
    }
}

impl Day for Day9 {}
