use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day3;

impl fmt::Display for Day3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 3rd")
    }
}

impl Day for Day3 {}
