use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day8;

impl fmt::Display for Day8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 8th")
    }
}

impl Day for Day8 {}
