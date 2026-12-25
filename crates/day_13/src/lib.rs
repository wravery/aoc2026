use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day13;

impl fmt::Display for Day13 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 13th")
    }
}

impl Day for Day13 {}
