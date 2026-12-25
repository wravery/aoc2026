use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day5;

impl fmt::Display for Day5 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 5th")
    }
}

impl Day for Day5 {}
