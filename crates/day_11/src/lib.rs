use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day11;

impl fmt::Display for Day11 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 11th")
    }
}

impl Day for Day11 {}
