use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day15;

impl fmt::Display for Day15 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 15th")
    }
}

impl Day for Day15 {}
