use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day2;

impl fmt::Display for Day2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 2nd")
    }
}

impl Day for Day2 {}
