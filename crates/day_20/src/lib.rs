use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day20;

impl fmt::Display for Day20 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 20th")
    }
}

impl Day for Day20 {}
