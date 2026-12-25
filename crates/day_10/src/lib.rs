use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day10;

impl fmt::Display for Day10 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 10th")
    }
}

impl Day for Day10 {}
