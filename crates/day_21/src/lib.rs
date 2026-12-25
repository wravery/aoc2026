use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day21;

impl fmt::Display for Day21 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 21st")
    }
}

impl Day for Day21 {}
