use puzzle::*;
use std::{fmt, result};

#[derive(Default)]
pub struct Day4;

impl fmt::Display for Day4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 4th")
    }
}

#[derive(PartialEq, Clone, Copy, Debug, Default)]
enum Color {
    #[default]
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> result::Result<Self, Self::Error> {
        Ok(match value {
            '?' => Self::Unknown,
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            ch => return Err(format!("Unknown color code: {ch}")),
        })
    }
}

impl From<Color> for char {
    fn from(value: Color) -> Self {
        match value {
            Color::Unknown => '?',
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ch = char::from(*self);
        write!(f, "{ch}")
    }
}

impl Color {
    fn test_output(&self, value: Self) -> bool {
        value == Self::Unknown || value == *self
    }
}

#[derive(PartialEq, Clone, Default, Debug)]
struct Program(Vec<Color>);

impl TryFrom<&str> for Program {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        Ok(Self(
            value
                .chars()
                .map(Color::try_from)
                .collect::<result::Result<_, _>>()?,
        ))
    }
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let program: String = self.0.iter().copied().map(char::from).collect();
        write!(f, "{program}")
    }
}

impl Program {
    fn test_output(&self, output: &Self) -> bool {
        !self.0.is_empty()
            && (0..output.0.len())
                .map(|index| self.0[index % self.0.len()])
                .zip(output.0.iter())
                .all(|(expect, output)| expect.test_output(*output))
    }

    fn minimum_program(self) -> result::Result<Self, String> {
        for index in 0..(self.0.len()) {
            let mut trial = Program((self.0.as_slice())[0..index].to_vec());
            for (mut offset, color) in trial.0.iter_mut().enumerate() {
                offset += index;
                while *color == Color::Unknown && offset < self.0.len() {
                    *color = self.0[offset];
                    offset += index;
                }
            }

            if trial.test_output(&self) {
                return Ok(trial);
            }
        }

        Ok(self)
    }
}

fn parse_barcodes(input: &str) -> impl Iterator<Item = result::Result<Program, String>> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(Program::try_from)
}

fn parse_multiline_barcode(input: &str) -> result::Result<Program, String> {
    let input: Vec<_> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    Program::try_from(input.join("").as_str())
}

impl Day for Day4 {
    fn part_1(&self, input: &str) -> Result<String> {
        let total = parse_barcodes(input)
            .map(|program| program?.minimum_program())
            .try_fold(0, |total, program| Ok(total + program?.0.len()))
            .map_err(Error::Part1Error)?;
        Ok(total.to_string())
    }

    fn part_2(&self, input: &str) -> Result<String> {
        let program = parse_multiline_barcode(input)
            .and_then(|program| program.minimum_program())
            .map_err(Error::Part2Error)?;
        Ok(program.0.len().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_barcodes() {
        let programs: Vec<_> = parse_barcodes(
            r#"
                rgbrgbrgbr
                ?rv
                o??v???y
                ??bg?v??
                ??b?????
                ???
            "#,
        )
        .map(|program| Ok::<_, String>(program?.to_string()))
        .collect::<result::Result<_, _>>()
        .expect("failed to parse barcodes");
        let programs: Vec<_> = programs.iter().map(String::as_str).collect();

        assert_eq!(
            programs,
            vec![
                "rgbrgbrgbr",
                "?rv",
                "o??v???y",
                "??bg?v??",
                "??b?????",
                "???"
            ]
        );
    }

    #[test]
    fn test_program_test_output() {
        let output = Program::try_from("rgbrgbrgbr").expect("case 1 failed");
        let program = Program::try_from("rgb").expect("case 1 failed");
        assert!(program.test_output(&output));

        let output = Program::try_from("?rv").expect("case 2 failed");
        let program = Program::try_from("vr").expect("case 2 failed");
        assert!(program.test_output(&output));

        let output = Program::try_from("o??v???y").expect("case 3 failed");
        let program = Program::try_from("o?yv?").expect("case 3 failed");
        assert!(program.test_output(&output));

        let output = Program::try_from("??bg?v??").expect("case 4 failed");
        let program = Program::try_from("?vbg").expect("case 4 failed");
        assert!(program.test_output(&output));

        let output = Program::try_from("??b?????").expect("case 5 failed");
        let program = Program::try_from("b").expect("case 5 failed");
        assert!(program.test_output(&output));

        let output = Program::try_from("???").expect("case 6 failed");
        let program = Program::try_from("?").expect("case 6 failed");
        assert!(program.test_output(&output));
    }

    #[test]
    fn test_minimum_program() {
        let output = Program::try_from("rgbrgbrgbr").expect("case 1 failed");
        let result = output.minimum_program().expect("case 1 failed").to_string();
        assert_eq!(result, "rgb");

        let output = Program::try_from("?rv").expect("case 2 failed");
        let result = output.minimum_program().expect("case 2 failed").to_string();
        assert_eq!(result, "vr");

        let output = Program::try_from("o??v???y").expect("case 3 failed");
        let result = output.minimum_program().expect("case 3 failed").to_string();
        assert_eq!(result, "o?yv?");

        let output = Program::try_from("??bg?v??").expect("case 4 failed");
        let result = output.minimum_program().expect("case 4 failed").to_string();
        assert_eq!(result, "?vbg");

        let output = Program::try_from("??b?????").expect("case 5 failed");
        let result = output.minimum_program().expect("case 5 failed").to_string();
        assert_eq!(result, "b");

        let output = Program::try_from("???").expect("case 6 failed");
        let result = output.minimum_program().expect("case 6 failed").to_string();
        assert_eq!(result, "?");
    }

    #[test]
    fn test_part_1() {
        let day = Day4::default();
        let result = day.part_1("rgbrgbrgbr").expect("case 1 failed");
        assert_eq!(result, "3");

        let result = day.part_1("?rv").expect("case 2 failed");
        assert_eq!(result, "2");

        let result = day.part_1("o??v???y").expect("case 3 failed");
        assert_eq!(result, "5");

        let result = day.part_1("??bg?v??").expect("case 4 failed");
        assert_eq!(result, "4");

        let result = day.part_1("??b?????").expect("case 5 failed");
        assert_eq!(result, "1");

        let result = day.part_1("???").expect("case 6 failed");
        assert_eq!(result, "1");

        let result = day
            .part_1(
                r#"
                    rgbrgbrgbr
                    ?rv
                    o??v???y
                    ??bg?v??
                    ??b?????
                    ???
                "#,
            )
            .expect("full test case failed");
        assert_eq!(result, "16");
    }

    #[test]
    fn test_part_2() {
        let day = Day4::default();
        let result = day
            .part_2(
                r#"
                    rro??
                    ?g
                    ?g???
                    ??r?????
                    ??g?
                    ??
                    yy?v?o
                    ???v
                    b?g??
                    ?y??v?or
                    ????r?o
                    ??
                    ?????
                    ?r??v?r
                "#,
            )
            .expect("full test case failed");
        assert_eq!(result, "16");
    }
}
