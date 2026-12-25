use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day14;

impl fmt::Display for Day14 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 14th")
    }
}

impl Day for Day14 {}
