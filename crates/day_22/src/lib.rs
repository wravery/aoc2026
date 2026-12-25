use puzzle::*;
use std::fmt;

#[derive(Default)]
pub struct Day22;

impl fmt::Display for Day22 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 22nd")
    }
}

impl Day for Day22 {}
