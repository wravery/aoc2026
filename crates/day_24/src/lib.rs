use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day24;

impl fmt::Display for Day24 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 24th")
    }
}

impl Day for Day24 {}
