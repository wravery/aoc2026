use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day25;

impl fmt::Display for Day25 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 25th")
    }
}

impl Day for Day25 {}
