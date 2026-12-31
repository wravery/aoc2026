use puzzle::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, ops, result,
};

#[derive(Default)]
pub struct Day7;

impl fmt::Display for Day7 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 7th")
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Token(String);

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = &self.0;
        write!(f, "{name}")
    }
}

impl TryFrom<&str> for Token {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        if value.chars().all(|ch| ('A'..='Z').contains(&ch)) {
            Ok(Self(value.to_owned()))
        } else {
            Err(format!("Failed to parse location: {value}"))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Location {
    x: i32,
    y: i32,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { x, y } = self;
        write!(f, "{x},{y}")
    }
}

impl TryFrom<&str> for Location {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        let values: Vec<_> = value.split(',').collect();
        match values.as_slice() {
            [x, y] => {
                let x = x
                    .parse()
                    .map_err(|_| format!("Invalid x coordinate: {x}"))?;
                let y = y
                    .parse()
                    .map_err(|_| format!("Invalid y coordinate: {y}"))?;
                Ok(Self { x, y })
            }
            _ => Err(format!("Unrecognized location: {value}")),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Offset {
    x: i32,
    y: i32,
}

impl ops::Neg for Offset {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl fmt::Display for Offset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { x, y } = self;
        write!(f, "{x:+},{y:+}")
    }
}

impl TryFrom<&str> for Offset {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        let Location { x, y } = Location::try_from(value)?;
        Ok(Self { x, y })
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Instruction {
    Absolute {
        token: Token,
        location: Location,
    },
    Relative {
        token: Token,
        offset: Offset,
        from: Token,
    },
    Between {
        token: Token,
        first: Token,
        second: Token,
    },
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absolute { token, location } => write!(f, "{token} is at {location}"),
            Self::Relative {
                token,
                offset,
                from,
            } => write!(f, "{token} is {offset} from {from}"),
            Self::Between {
                token,
                first,
                second,
            } => write!(f, "{token} is between {first} and {second}"),
        }
    }
}

impl TryFrom<&str> for Instruction {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        let tokens: Vec<_> = value.split_whitespace().collect();
        Ok(match tokens.as_slice() {
            [token, "is", "at", location] => {
                let token = Token::try_from(*token)?;
                let location = Location::try_from(*location)?;
                Self::Absolute { token, location }
            }
            [token, "is", offset, "from", from] => {
                let token = Token::try_from(*token)?;
                let offset = Offset::try_from(*offset)?;
                let from = Token::try_from(*from)?;
                Self::Relative {
                    token,
                    offset,
                    from,
                }
            }
            [token, "is", "between", first, "and", second] => {
                let token = Token::try_from(*token)?;
                let first = Token::try_from(*first)?;
                let second = Token::try_from(*second)?;
                Self::Between {
                    token,
                    first,
                    second,
                }
            }
            _ => return Err(format!("Unrecognized instruction: {value}")),
        })
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct BetweenLink {
    first: Token,
    second: Token,
}

impl BetweenLink {
    fn new(first: &Token, second: &Token) -> Self {
        let (first, second) = if first < second {
            (first, second)
        } else {
            (second, first)
        };
        Self {
            first: first.clone(),
            second: second.clone(),
        }
    }
}

#[derive(Clone, Default, Debug)]
struct Map {
    tokens: BTreeMap<Token, Location>,
    locations: BTreeMap<Location, BTreeSet<Token>>,
    aliases: BTreeMap<Token, BTreeSet<Token>>,
    relative: BTreeMap<Token, BTreeMap<Token, Offset>>,
    between: BTreeMap<Token, BTreeSet<BetweenLink>>,
}

impl Map {
    fn add_instruction(&mut self, instruction: Instruction) {
        match &instruction {
            Instruction::Absolute { token, location } => {
                self.add_location(token, *location);
            }
            Instruction::Relative {
                token,
                offset,
                from,
            } => {
                self.add_relative(token, *offset, from);
                self.add_relative(from, -*offset, token);
            }
            Instruction::Between {
                token,
                first,
                second,
            } => {
                self.add_between(token, first, second);
            }
        }
    }

    fn get_location<'a>(&'a self, token: &'a Token) -> Option<Location> {
        self.tokens
            .get(token)
            .or_else(|| {
                self.aliases
                    .get(token)
                    .and_then(|aliases| aliases.iter().find_map(|alias| self.tokens.get(alias)))
            })
            .copied()
    }

    fn find_token(&self, token: &Token) -> result::Result<Location, String> {
        self.get_location(token)
            .ok_or_else(|| format!("Token not found: {token}"))
    }

    fn add_location(&mut self, token: &Token, location: Location) -> bool {
        if self.tokens.insert(token.clone(), location).is_some() {
            return false;
        }

        let tokens = self.locations.entry(location).or_default();
        tokens.insert(token.clone());
        true
    }

    fn add_relative(&mut self, token: &Token, offset: Offset, from: &Token) -> bool {
        let relative = self.relative.entry(token.clone()).or_default();
        if relative.insert(from.clone(), offset).is_some() {
            return false;
        }

        let relative = self.relative.entry(from.clone()).or_default();
        relative.insert(token.clone(), -offset);
        true
    }

    fn add_between(&mut self, token: &Token, first: &Token, second: &Token) -> bool {
        let link = BetweenLink::new(first, second);
        let between = self.between.entry(token.clone()).or_default();
        between.insert(link)
    }

    fn find_aliases(&mut self) {
        let mut added: BTreeMap<Token, BTreeSet<Token>> = Default::default();

        // Make sure all of the tokens that we know about at the same locations are aliased.
        for aliases in self.locations.values() {
            for token in aliases {
                let original = self.aliases.get(token);
                added.entry(token.clone()).or_default().extend(
                    aliases
                        .iter()
                        .filter_map(|alias| {
                            if alias != token
                                && !original.map_or(false, |original| original.contains(alias))
                            {
                                Some(alias)
                            } else {
                                None
                            }
                        })
                        .cloned(),
                );
            }
        }

        // If any tokens point to the same relative location, add an alias.
        for (token, relative) in self.relative.iter() {
            let original = self.aliases.get(token);
            added.entry(token.clone()).or_default().extend(
                self.relative
                    .iter()
                    .filter_map(|(alias, other)| {
                        if alias != token
                            && !original.map_or(false, |original| original.contains(alias))
                            && relative.iter().any(|(from, offset)| {
                                other.get(from).map_or(false, |other| offset == other)
                            })
                        {
                            Some(alias)
                        } else {
                            None
                        }
                    })
                    .cloned(),
            );
        }

        // If any tokens point to the same between location, add an alias.
        for (token, between) in self.between.iter() {
            let original = self.aliases.get(token);
            added.entry(token.clone()).or_default().extend(
                self.between
                    .iter()
                    .filter_map(|(alias, other)| {
                        if alias != token
                            && !original.map_or(false, |original| original.contains(alias))
                            && between.iter().any(|link| other.contains(link))
                        {
                            Some(alias)
                        } else {
                            None
                        }
                    })
                    .cloned(),
            );
        }

        // Merge all of the unique new aliases.
        for (token, aliases) in added {
            if aliases.is_empty() {
                continue;
            }

            if !self.tokens.contains_key(&token)
                && let Some(&location) = aliases.iter().find_map(|alias| self.tokens.get(alias))
            {
                self.add_location(&token, location);
            }

            let relative: BTreeMap<Token, Offset> = aliases
                .iter()
                .filter_map(|alias| self.relative.get(alias))
                .flat_map(|relative| {
                    relative
                        .iter()
                        .map(|(token, &offset)| (token.clone(), offset))
                })
                .collect();

            if !relative.is_empty() {
                self.relative
                    .entry(token.clone())
                    .or_default()
                    .extend(relative);
            }

            let between: BTreeSet<BetweenLink> = aliases
                .iter()
                .filter_map(|alias| self.between.get(alias))
                .flat_map(|between| between.iter().cloned())
                .collect();

            if !between.is_empty() {
                self.between
                    .entry(token.clone())
                    .or_default()
                    .extend(between);
            }

            self.aliases.entry(token).or_default().extend(aliases);
        }
    }

    fn find_relative(&self, token: &Token) -> Option<Location> {
        self.relative
            .get(token)
            .and_then(|relative| {
                relative.iter().find_map(|(from, offset)| {
                    let location = self.get_location(from)?;
                    Some(Location {
                        x: location.x + offset.x,
                        y: location.y + offset.y,
                    })
                })
            })
            .or_else(|| {
                self.relative.iter().find_map(|(alias, relative)| {
                    relative.iter().find_map(|(from, &offset)| {
                        if from != token {
                            return None;
                        }

                        let location = self.get_location(alias)?;
                        Some(Location {
                            x: location.x - offset.x,
                            y: location.y - offset.y,
                        })
                    })
                })
            })
    }

    fn find_between(&self, token: &Token) -> Option<Location> {
        self.between
            .get(token)
            .and_then(|between| {
                between.iter().find_map(|BetweenLink { first, second }| {
                    let (first, second) = (self.get_location(first)?, self.get_location(second)?);
                    Some(Location {
                        x: first.x.midpoint(second.x),
                        y: first.y.midpoint(second.y),
                    })
                })
            })
            .or_else(|| {
                self.between.iter().find_map(|(middle, between)| {
                    between.iter().find_map(|BetweenLink { first, second }| {
                        let other = if first == token {
                            Some(second)
                        } else if second == token {
                            Some(first)
                        } else {
                            None
                        }?;

                        let (middle, other) =
                            (self.get_location(middle)?, self.get_location(other)?);
                        Some(Location {
                            x: middle.x - other.x + middle.x,
                            y: middle.y - other.y + middle.y,
                        })
                    })
                })
            })
    }
}

impl TryFrom<&str> for Map {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        let instructions: BTreeSet<_> = value
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.is_empty() {
                    None
                } else {
                    Some(Instruction::try_from(line))
                }
            })
            .collect::<result::Result<_, _>>()?;

        let mut result = Self::default();
        for instruction in instructions {
            result.add_instruction(instruction);
        }

        loop {
            result.find_aliases();

            let token_count = result.tokens.len();
            let mut found: BTreeMap<&Token, Location> = Default::default();
            let missing: BTreeSet<_> = result
                .relative
                .keys()
                .chain(
                    result
                        .relative
                        .values()
                        .flat_map(|relative| relative.keys()),
                )
                .chain(result.between.keys())
                .chain(result.between.values().flat_map(|between| {
                    between
                        .iter()
                        .flat_map(|BetweenLink { first, second }| [first, second])
                }))
                .filter(|token| !result.tokens.contains_key(token))
                .cloned()
                .collect();

            eprintln!("Mapped {token_count} (missing: {})", missing.len());

            for token in missing.iter() {
                let location = result
                    .find_between(token)
                    .or_else(|| result.find_relative(token));

                if let Some(location) = location {
                    found.insert(token, location);
                }
            }

            for (token, location) in found {
                result.add_location(token, location);
                if let Some(aliases) = result.aliases.get(token).cloned() {
                    for alias in &aliases {
                        result.add_location(alias, location);
                    }
                }
            }

            if token_count == result.tokens.len() {
                eprintln!("Debug Map: {result:?}");
                break;
            }
        }

        Ok(result)
    }
}

impl Day for Day7 {
    fn part_1(&self, input: &str) -> Result<String> {
        Map::try_from(input)
            .and_then(|map| Ok(map.find_token(&Token(String::from("SHOVEL")))?.to_string()))
            .map_err(Error::Part1Error)
    }

    fn part_2(&self, input: &str) -> Result<String> {
        Map::try_from(input)
            .and_then(|map| Ok(map.find_token(&Token(String::from("X")))?.to_string()))
            .map_err(Error::Part2Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_token() {
        let result = Token::try_from("A").expect("parse 'A' failed");
        assert_eq!(result.0, "A");
        let result = Token::try_from("a").expect_err("parse 'a' should fail");
        assert_eq!(result, "Failed to parse location: a");

        let result = Token::try_from("N").expect("parse 'N' failed");
        assert_eq!(result.0, "N");
        let result = Token::try_from("n").expect_err("parse 'n' should fail");
        assert_eq!(result, "Failed to parse location: n");

        let result = Token::try_from("Z").expect("parse 'Z' failed");
        assert_eq!(result.0, "Z");
        let result = Token::try_from("z").expect_err("parse 'z' should fail");
        assert_eq!(result, "Failed to parse location: z");

        let result = Token::try_from("SHOVEL").expect("parse 'SHOVEL' failed");
        assert_eq!(result.0, "SHOVEL");
    }

    #[test]
    fn test_parse_instruction() {
        let result = Instruction::try_from("A is at 10606,13707").expect("parse case 1 failed");
        assert_eq!(
            result,
            Instruction::Absolute {
                token: Token(String::from("A")),
                location: Location { x: 10606, y: 13707 }
            }
        );

        let result = Instruction::try_from("B is +17,-161 from A").expect("parse case 2 failed");
        assert_eq!(
            result,
            Instruction::Relative {
                token: Token(String::from("B")),
                offset: Offset { x: 17, y: -161 },
                from: Token(String::from("A"))
            }
        );

        let result = Instruction::try_from("C is -91,+60 from D").expect("parse case 3 failed");
        assert_eq!(
            result,
            Instruction::Relative {
                token: Token(String::from("C")),
                offset: Offset { x: -91, y: 60 },
                from: Token(String::from("D"))
            }
        );

        let result = Instruction::try_from("E is at 10379,13888").expect("parse case 4 failed");
        assert_eq!(
            result,
            Instruction::Absolute {
                token: Token(String::from("E")),
                location: Location { x: 10379, y: 13888 }
            }
        );

        let result = Instruction::try_from("G is +0,-0 from H").expect("parse case 5 failed");
        assert_eq!(
            result,
            Instruction::Relative {
                token: Token(String::from("G")),
                offset: Offset { x: 0, y: 0 },
                from: Token(String::from("H"))
            }
        );

        let result =
            Instruction::try_from("SHOVEL is between F and C").expect("parse case 6 failed");
        assert_eq!(
            result,
            Instruction::Between {
                token: Token(String::from("SHOVEL")),
                first: Token(String::from("F")),
                second: Token(String::from("C"))
            }
        );

        let result = Instruction::try_from("F is at 9960,13817").expect("parse case 7 failed");
        assert_eq!(
            result,
            Instruction::Absolute {
                token: Token(String::from("F")),
                location: Location { x: 9960, y: 13817 }
            }
        );

        let result = Instruction::try_from("D is between E and B").expect("parse case 8 failed");
        assert_eq!(
            result,
            Instruction::Between {
                token: Token(String::from("D")),
                first: Token(String::from("E")),
                second: Token(String::from("B"))
            }
        );
    }

    #[test]
    fn test_find_shovel() {
        let map = Map::try_from(
            r#"
                A is at 10606,13707
                B is +17,-161 from A
                C is -91,+60 from D
                E is at 10379,13888
                G is +0,-0 from H
                SHOVEL is between F and C
                F is at 9960,13817
                D is between E and B
            "#,
        )
        .expect("parse map failed");
        let result = map
            .find_token(&Token(String::from("SHOVEL")))
            .expect("failed to find 'SHOVEL'");
        assert_eq!(result, Location { x: 10185, y: 13797 });
    }

    #[test]
    fn test_part_1() {
        let day = Day7::default();
        let result = day
            .part_1(
                r#"
                    A is at 10606,13707
                    B is +17,-161 from A
                    C is -91,+60 from D
                    E is at 10379,13888
                    G is +0,-0 from H
                    SHOVEL is between F and C
                    F is at 9960,13817
                    D is between E and B
                "#,
            )
            .expect("test case failed");
        assert_eq!(result, "10185,13797");
    }

    fn get_sample_data() -> &'static Map {
        use std::sync::OnceLock;
        static SAMPLE_DATA: OnceLock<Map> = OnceLock::new();
        SAMPLE_DATA.get_or_init(|| {
            Map::try_from(include_str!("sample.txt")).expect("failed to parse sample")
        })
    }

    #[test]
    fn test_full_part_1() {
        let map = get_sample_data();
        let result = map
            .find_token(&Token(String::from("SHOVEL")))
            .expect("failed to find 'SHOVEL'");
        assert_eq!(result, Location { x: 15286, y: 14726 });
    }

    #[test]
    fn test_full_part_2() {
        let map = get_sample_data();
        let result = map
            .find_token(&Token(String::from("X")))
            .expect("failed to find 'X'");
        assert_eq!(result, Location { x: 15286, y: 14726 });
    }
}
