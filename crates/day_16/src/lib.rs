use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day16;

impl fmt::Display for Day16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 16th")
    }
}

impl Day for Day16 {}
