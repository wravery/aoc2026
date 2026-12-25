use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day18;

impl fmt::Display for Day18 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 18th")
    }
}

impl Day for Day18 {}
