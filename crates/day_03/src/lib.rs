use puzzle::*;
use std::{fmt, iter, result};

#[derive(Default)]
pub struct Day3;

impl fmt::Display for Day3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 3rd")
    }
}

#[derive(PartialEq, Copy, Clone)]
enum Spot {
    Empty,
    Tree,
}

impl TryFrom<char> for Spot {
    type Error = String;

    fn try_from(value: char) -> result::Result<Self, Self::Error> {
        match value {
            '.' => Ok(Spot::Empty),
            '#' => Ok(Spot::Tree),
            ch => Err(format!("Unrecognized marker: {ch}")),
        }
    }
}

impl From<&Spot> for char {
    fn from(value: &Spot) -> Self {
        match value {
            Spot::Empty => '.',
            Spot::Tree => '#',
        }
    }
}

impl fmt::Debug for Spot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ch: char = self.into();
        write!(f, "{ch}")
    }
}

#[derive(PartialEq)]
struct Forest {
    spots: Vec<Vec<Spot>>,
}

impl TryFrom<&str> for Forest {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        Ok(Self {
            spots: value
                .lines()
                .filter_map(|row| {
                    let row = row.trim();
                    if row.is_empty() { None } else { Some(row) }
                })
                .map(|row| row.chars().map(Spot::try_from).collect())
                .collect::<result::Result<_, _>>()?,
        })
    }
}

impl fmt::Debug for Forest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.spots {
            let line: String = row.iter().map(char::from).chain(iter::once('\n')).collect();
            writeln!(f, "{line}")?;
        }
        Ok(())
    }
}

impl Forest {
    fn count_squares(&self) -> usize {
        self.spots
            .iter()
            .enumerate()
            .map(|(line, top)| {
                let end = top.len().min(self.spots.len() - line);
                if end <= 1 {
                    return 0;
                }

                (0..(top.len() - 1))
                    .into_iter()
                    .filter(|start| matches!(top[*start], Spot::Tree))
                    .map(|start| {
                        (1..end.min(top.len() - start))
                            .into_iter()
                            .filter(|size| {
                                let bottom = &self.spots[line + size];
                                matches!(
                                    (
                                        top[start + size],
                                        bottom.get(start),
                                        bottom.get(start + size)
                                    ),
                                    (Spot::Tree, Some(Spot::Tree), Some(Spot::Tree))
                                )
                            })
                            .count()
                    })
                    .sum()
            })
            .sum()
    }

    fn count_rotated(&self) -> usize {
        self.spots
            .iter()
            .enumerate()
            .map(|(line, top)| {
                let end = top.len().min(self.spots.len() - line);
                if end <= 1 {
                    return 0;
                }

                (0..(top.len() - 1))
                    .into_iter()
                    .filter(|start| matches!(top[*start], Spot::Tree))
                    .map(|start| {
                        (1..top.len())
                            .into_iter()
                            .map(|size| {
                                (0..=start)
                                    .into_iter()
                                    .filter(|offset| {
                                        let right = (start + size, line + offset);
                                        let bottom = (start + size - offset, line + size + offset);
                                        let left = (start - offset, line + size);
                                        let right = self
                                            .spots
                                            .get(right.1)
                                            .and_then(|row| row.get(right.0));
                                        let bottom = self
                                            .spots
                                            .get(bottom.1)
                                            .and_then(|row| row.get(bottom.0));
                                        let left =
                                            self.spots.get(left.1).and_then(|row| row.get(left.0));
                                        matches!(
                                            (right, bottom, left),
                                            (Some(Spot::Tree), Some(Spot::Tree), Some(Spot::Tree))
                                        )
                                    })
                                    .count()
                            })
                            .sum::<usize>()
                    })
                    .sum()
            })
            .sum()
    }
}

impl Day for Day3 {
    fn part_1(&self, input: &str) -> Result<String> {
        let forest = Forest::try_from(input).map_err(Error::Part1Error)?;
        let count = forest.count_squares();
        Ok(count.to_string())
    }

    fn part_2(&self, input: &str) -> Result<String> {
        let forest = Forest::try_from(input).map_err(Error::Part2Error)?;
        let count = forest.count_rotated();
        Ok(count.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_forest() {
        let forest = Forest::try_from(
            r#"
            #...#
            .....
            .....
            .....
            #...#
        "#,
        )
        .expect("failed to parse forest 1");
        let expected = Forest {
            spots: vec![
                vec![
                    Spot::Tree,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Tree,
                ],
                vec![
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                ],
                vec![
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                ],
                vec![
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                ],
                vec![
                    Spot::Tree,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Tree,
                ],
            ],
        };
        assert_eq!(forest, expected);

        let forest = Forest::try_from(
            r#"
            .....
            .....
            .##..
            .##..
            .....
        "#,
        )
        .expect("failed to parse forest 2");
        let expected = Forest {
            spots: vec![
                vec![
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                ],
                vec![
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                ],
                vec![
                    Spot::Empty,
                    Spot::Tree,
                    Spot::Tree,
                    Spot::Empty,
                    Spot::Empty,
                ],
                vec![
                    Spot::Empty,
                    Spot::Tree,
                    Spot::Tree,
                    Spot::Empty,
                    Spot::Empty,
                ],
                vec![
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                    Spot::Empty,
                ],
            ],
        };
        assert_eq!(forest, expected);
    }

    #[test]
    fn test_part_1() {
        let day = Day3::default();
        let result = day
            .part_1(
                r#"
                    #...#
                    .....
                    .....
                    .....
                    #...#
                "#,
            )
            .expect("case 1 failed");
        assert_eq!(result, "1", "case 1");

        let result = day
            .part_1(
                r#"
                    .#..#
                    .....
                    .....
                    .#..#
                    .....
                "#,
            )
            .expect("case 2 failed");
        assert_eq!(result, "1", "case 2");

        let result = day
            .part_1(
                r#"
                    .....
                    .....
                    .##..
                    .##..
                    .....
                "#,
            )
            .expect("case 3 failed");
        assert_eq!(result, "1", "case 3");

        let result = day
            .part_1(
                r#"
                    #.###
                    .##.#
                    ##.##
                    .#.#.
                    .##.#
                "#,
            )
            .expect("case 4 failed");
        assert_eq!(result, "1", "case 4");

        let result = day
            .part_1(
                r#"
                    #..#
                    .##.
                    .##.
                    #..#
                "#,
            )
            .expect("case 5 failed");
        assert_eq!(result, "2", "case 5");

        let result = day
            .part_1(
                r#"
                    #...#
                    .....
                    ..#.#
                    .....
                    #.#.#
                "#,
            )
            .expect("case 6 failed");
        assert_eq!(result, "2", "case 6");

        let result = day
            .part_1(
                r#"
                    #...#..
                    .......
                    ..#...#
                    .......
                    #...#..
                    .......
                    ..#...#
                "#,
            )
            .expect("case 7 failed");
        assert_eq!(result, "2", "case 7");

        let result = day
            .part_1(
                r#"
                    .##..
                    .##.#
                    .....
                    #.##.
                    ..##.
                "#,
            )
            .expect("case 8 failed");
        assert_eq!(result, "2", "case 8");

        let result = day
            .part_1(
                r#"
                    #.#.#
                    .....
                    #.#.#
                    .....
                    #.#.#
                "#,
            )
            .expect("case 9 failed");
        assert_eq!(result, "5", "case 9");

        let result = day
            .part_1(
                r#"
                    #####
                    #####
                    #####
                    #####
                    #####
                "#,
            )
            .expect("case 10 failed");
        assert_eq!(result, "30", "case 10");
    }

    #[test]
    fn test_part_2() {
        let day = Day3::default();
        let result = day
            .part_2(
                r#"
                    #...#
                    .....
                    .....
                    .....
                    #...#
                "#,
            )
            .expect("case 1 failed");
        assert_eq!(result, "1", "case 1");

        let result = day
            .part_2(
                r#"
                    .#...
                    ....#
                    .....
                    #....
                    ...#.
                "#,
            )
            .expect("case 2 failed");
        assert_eq!(result, "1", "case 2");

        let result = day
            .part_2(
                r#"
                    ..#..
                    .....
                    #...#
                    .....
                    ..#..
                "#,
            )
            .expect("case 3 failed");
        assert_eq!(result, "1", "case 3");

        let result = day
            .part_2(
                r#"
                    ....#..
                    .......
                    #......
                    .......
                    ......#
                    .......
                    ..#....
                "#,
            )
            .expect("case 4 failed");
        assert_eq!(result, "1", "case 4");

        let result = day
            .part_2(
                r#"
                    #..#..#
                    .......
                    .......
                    #..#..#
                    .......
                    .......
                    #..#..#
                "#,
            )
            .expect("case 5 failed");
        assert_eq!(result, "6", "case 5");

        let result = day
            .part_2(
                r#"
                    ..#....
                    ....#..
                    .#....#
                    ...#...
                    #....#.
                    ..#....
                    ....#..
                    "#,
            )
            .expect("case 6 failed");
        assert_eq!(result, "6", "case 6");

        let result = day
            .part_2(
                r#"
                    #.###
                    .##.#
                    ##.##
                    .#.#.
                    .##.#
                "#,
            )
            .expect("case 7 failed");
        assert_eq!(result, "5", "case 7");

        let result = day
            .part_2(
                r#"
                    #######
                    #######
                    #######
                    #######
                    #######
                    #######
                    #######
                "#,
            )
            .expect("case 8 failed");
        assert_eq!(result, "196", "case 8");
    }
}
