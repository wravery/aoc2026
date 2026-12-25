use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day7;

impl fmt::Display for Day7 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 7th")
    }
}

impl Day for Day7 {}
