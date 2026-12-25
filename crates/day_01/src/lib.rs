use puzzle::*;
use std::{cmp::Ordering, collections::BTreeMap, fmt};

#[derive(Default)]
pub struct Day1;

impl fmt::Display for Day1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 1st")
    }
}

fn solve(input: &str, compare: fn(&usize, &usize) -> Ordering) -> Result<String> {
    let mut counts: BTreeMap<u32, usize> = Default::default();
    for (line, value) in input.lines().enumerate() {
        let value = value
            .parse::<u32>()
            .map_err(|err| Error::Part1Error(format!("Line {line}: {err:?}")))?;
        counts.entry(value).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_by(|(_, a), (_, b)| compare(a, b));
    Ok(ranked
        .into_iter()
        .take(3)
        .map(|(value, _)| value)
        .product::<u32>()
        .to_string())
}

impl Day for Day1 {
    fn part_1(&self, input: &str) -> Result<String> {
        solve(input, |a, b| b.cmp(a))
    }

    fn part_2(&self, input: &str) -> Result<String> {
        solve(input, |a, b| a.cmp(b))
    }
}
