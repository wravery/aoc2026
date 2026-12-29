use puzzle::*;
use std::{collections::BTreeSet, fmt, iter, result};

#[derive(Default)]
pub struct Day5;

impl fmt::Display for Day5 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 5th")
    }
}

#[derive(Copy, Clone, Default, PartialEq, Debug)]
enum Digit {
    #[default]
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
}

impl TryFrom<char> for Digit {
    type Error = String;

    fn try_from(value: char) -> result::Result<Self, Self::Error> {
        Ok(match value {
            '0' => Self::Zero,
            '1' => Self::One,
            '2' => Self::Two,
            '3' => Self::Three,
            '4' => Self::Four,
            '5' => Self::Five,
            '6' => Self::Six,
            '7' => Self::Seven,
            '8' => Self::Eight,
            '9' => Self::Nine,
            ch => return Err(format!("Unknown digit: {ch}")),
        })
    }
}

impl From<Digit> for u32 {
    fn from(value: Digit) -> Self {
        match value {
            Digit::Zero => 0,
            Digit::One => 1,
            Digit::Two => 2,
            Digit::Three => 3,
            Digit::Four => 4,
            Digit::Five => 5,
            Digit::Six => 6,
            Digit::Seven => 7,
            Digit::Eight => 8,
            Digit::Nine => 9,
        }
    }
}

impl fmt::Display for Digit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ch = u32::from(*self);
        write!(f, "{ch}")
    }
}

#[derive(Clone, PartialEq, Debug)]
struct DisplayNumber(Vec<Digit>);

impl TryFrom<&str> for DisplayNumber {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        Ok(Self(
            value
                .chars()
                .map(Digit::try_from)
                .collect::<result::Result<_, _>>()?,
        ))
    }
}

impl TryFrom<&DisplayNumber> for u32 {
    type Error = String;

    fn try_from(value: &DisplayNumber) -> result::Result<Self, Self::Error> {
        value
            .0
            .iter()
            .rev()
            .enumerate()
            .try_fold(0, |value, (index, &digit)| {
                let index = u32::try_from(index)
                    .map_err(|err| format!("DisplayNumber overflow: {err:?}"))?;
                Ok(value + (10_u32.pow(index) * u32::from(digit)))
            })
    }
}

impl Default for DisplayNumber {
    fn default() -> Self {
        Self(vec![Default::default()])
    }
}

impl fmt::Display for DisplayNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for digit in self.0.iter() {
            write!(f, "{digit}")?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum FancyButton {
    Number(Digit),
    Multiply(Digit),
    Divide(Digit),
    Replace(Digit, Digit),
    Octal,
    Backspace,
}

impl TryFrom<&str> for FancyButton {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        let pattern: Vec<_> = value.chars().collect();
        Ok(match pattern.as_slice() {
            ['[', a, ']'] => Self::Number(Digit::try_from(*a)?),
            ['[', '*', a, ']'] => Self::Multiply(Digit::try_from(*a)?),
            ['[', '/', a, ']'] => Self::Divide(Digit::try_from(*a)?),
            ['[', a, '-', '>', b, ']'] => Self::Replace(Digit::try_from(*a)?, Digit::try_from(*b)?),
            ['[', 'o', 'c', 't', ']'] => Self::Octal,
            ['[', 'b', 'k', 's', 'p', ']'] => Self::Backspace,
            _ => return Err(format!("Unrecognized button: {value}")),
        })
    }
}

impl fmt::Display for FancyButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(a) => write!(f, "[{a}]"),
            Self::Multiply(a) => write!(f, "[*{a}]"),
            Self::Divide(a) => write!(f, "[/{a}]"),
            Self::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Self::Octal => write!(f, "[oct]"),
            Self::Backspace => write!(f, "[bksp]"),
        }
    }
}

impl FancyButton {
    fn press(self, display: DisplayNumber) -> result::Result<DisplayNumber, String> {
        assert!(!display.0.is_empty());
        Ok(match (self, display.0.as_slice()) {
            (Self::Number(digit), [Digit::Zero]) => DisplayNumber(vec![digit]),
            (Self::Number(digit), value) => DisplayNumber(
                value
                    .into_iter()
                    .copied()
                    .chain(iter::once(digit))
                    .collect(),
            ),
            (Self::Multiply(Digit::Zero), _) => DisplayNumber(vec![Digit::Zero]),
            (Self::Multiply(Digit::One) | Self::Divide(Digit::One), _) => display,
            (Self::Multiply(digit), _) => {
                let value = u32::try_from(&display)? * u32::from(digit);
                DisplayNumber::try_from(value.to_string().as_str())?
            }
            (Self::Divide(Digit::Zero), _) => return Err(format!("Divide by 0: {display}")),
            (Self::Divide(digit), _) => {
                let value = u32::try_from(&display)? / u32::from(digit);
                DisplayNumber::try_from(value.to_string().as_str())?
            }
            (Self::Replace(a, b), _) if a == b => display,
            (Self::Replace(a, b), value) => DisplayNumber(
                value
                    .iter()
                    .copied()
                    .map(|digit| if digit == a { b } else { digit })
                    .collect(),
            ),
            (Self::Octal, _) => {
                let value = u32::try_from(&display)?;
                DisplayNumber::try_from(format!("{value:o}").as_str())?
            }
            (Self::Backspace, [_]) => Default::default(),
            (Self::Backspace, _) => {
                let mut value = display.0;
                value.truncate(value.len() - 1);
                DisplayNumber(value)
            }
        })
    }
}

#[derive(Clone, PartialEq, Debug)]
struct FancyMicrowave(Vec<FancyButton>);

impl TryFrom<&str> for FancyMicrowave {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        Ok(Self(
            value
                .trim()
                .split_whitespace()
                .filter_map(|token| {
                    if token.is_empty() {
                        None
                    } else {
                        Some(FancyButton::try_from(token))
                    }
                })
                .collect::<result::Result<_, _>>()?,
        ))
    }
}

impl fmt::Display for FancyMicrowave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut separator = "";
        for button in &self.0 {
            write!(f, "{separator}{button}")?;
            separator = " ";
        }
        Ok(())
    }
}

impl FancyMicrowave {
    fn count_combinations(
        &self,
        display: DisplayNumber,
        depth: usize,
    ) -> result::Result<BTreeSet<u32>, String> {
        let mut combinations = BTreeSet::from([u32::try_from(&display)?]);
        if depth > 0 && !self.0.is_empty() {
            for button in &self.0 {
                let display = button.press(display.clone())?;
                combinations.insert(u32::try_from(&display)?);
                let mut next = self.count_combinations(display, depth - 1)?;
                combinations.append(&mut next);
            }
        }
        Ok(combinations)
    }

    fn count_all(&self) -> result::Result<BTreeSet<u32>, String> {
        let mut combinations = BTreeSet::from([0]);
        let mut next: Vec<u32> = Vec::with_capacity(self.0.len());
        loop {
            for value in &combinations {
                let display = DisplayNumber::try_from(format!("{value}").as_str())?;
                for button in &self.0 {
                    let display = button.press(display.clone())?;
                    if display.0.len() <= 4 {
                        let value = u32::try_from(&display)?;
                        if !combinations.contains(&value) {
                            next.push(value)
                        }
                    }
                }
            }

            if next.is_empty() {
                break;
            }

            combinations.extend(next.iter().copied());
            next.clear();
        }

        Ok(combinations)
    }
}

impl Day for Day5 {
    fn part_1(&self, input: &str) -> Result<String> {
        let combinations = FancyMicrowave::try_from(input)
            .and_then(|microwave| microwave.count_combinations(Default::default(), 3))
            .map_err(Error::Part1Error)?;
        Ok(combinations.into_iter().sum::<u32>().to_string())
    }

    fn part_2(&self, input: &str) -> Result<String> {
        let combinations = FancyMicrowave::try_from(input)
            .and_then(|microwave| microwave.count_all())
            .map_err(Error::Part2Error)?;
        Ok(combinations.into_iter().sum::<u32>().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_microwave() {
        let microwave = FancyMicrowave::try_from(
            r#"
                [9] [*9] [/2] [1->9] [oct] [bksp]
            "#,
        )
        .expect("failed to parse");
        assert_eq!(
            microwave,
            FancyMicrowave(vec![
                FancyButton::Number(Digit::Nine),
                FancyButton::Multiply(Digit::Nine),
                FancyButton::Divide(Digit::Two),
                FancyButton::Replace(Digit::One, Digit::Nine),
                FancyButton::Octal,
                FancyButton::Backspace,
            ])
        )
    }

    #[test]
    fn test_part_1() {
        let day = Day5::default();
        let result = day
            .part_1(
                r#"
                [9] [*9] [/2] [1->9] [oct] [bksp]
            "#,
            )
            .expect("test case failed");
        assert_eq!(result, "4268");
    }

    #[test]
    fn test_part_2() {
        let day = Day5::default();
        let result = day
            .part_2(
                r#"
                [9] [*9] [/2] [1->9] [oct] [bksp]
            "#,
            )
            .expect("test case failed");
        assert_eq!(result, "35332647");
    }
}
