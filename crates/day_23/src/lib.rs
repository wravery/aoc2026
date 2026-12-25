use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day23;

impl fmt::Display for Day23 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 23rd")
    }
}

impl Day for Day23 {}
