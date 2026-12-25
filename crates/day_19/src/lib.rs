use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day19;

impl fmt::Display for Day19 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 19th")
    }
}

impl Day for Day19 {}
