use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day4;

impl fmt::Display for Day4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 4th")
    }
}

impl Day for Day4 {}
