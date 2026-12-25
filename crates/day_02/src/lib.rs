use puzzle::*;
use std::{fmt, sync::OnceLock};

#[derive(Default)]
pub struct Day2;

impl fmt::Display for Day2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 2nd")
    }
}

const NUM_WAYPOINTS: usize = 6;

fn waypoint_index(color: u8) -> u8 {
    static WAYPOINT_MAP: OnceLock<[u8; 256]> = OnceLock::new();
    WAYPOINT_MAP.get_or_init(|| {
        let mut map = [255u8; 256];
        map[usize::from(b'r')] = 0;
        map[usize::from(b'o')] = 1;
        map[usize::from(b'y')] = 2;
        map[usize::from(b'g')] = 3;
        map[usize::from(b'b')] = 4;
        map[usize::from(b'v')] = 5;
        map
    })[usize::from(color)]
}

fn distance(from_color: u8, to_color: u8) -> usize {
    let from = usize::from(waypoint_index(from_color));
    let to = usize::from(waypoint_index(to_color));
    let to = if to <= from { to + NUM_WAYPOINTS } else { to };
    to - from
}

fn parse_program(input: &str) -> std::result::Result<Vec<u8>, String> {
    input
        .chars()
        .map(|ch| match ch {
            'r' => Ok(b'r'),
            'o' => Ok(b'o'),
            'y' => Ok(b'y'),
            'g' => Ok(b'g'),
            'b' => Ok(b'b'),
            'v' => Ok(b'v'),
            ch => Err(format!("Unknown waypoint: '{ch}'")),
        })
        .collect()
}

fn total_distance(program: Vec<u8>) -> String {
    let mut current = b'r';
    let total_distance: usize = program
        .into_iter()
        .map(|color| {
            let segment = distance(current, color);
            current = color;
            segment
        })
        .sum();
    total_distance.to_string()
}

fn sort_program(mut program: Vec<u8>) -> Vec<u8> {
    program.sort_by_key(|ch| {
        let index = usize::from(waypoint_index(*ch));
        NUM_WAYPOINTS - if index == 0 { NUM_WAYPOINTS } else { index }
    });
    program
}

impl Day for Day2 {
    fn part_1(&self, input: &str) -> Result<String> {
        let program = parse_program(input).map_err(Error::Part1Error)?;
        Ok(total_distance(program))
    }

    fn part_2(&self, input: &str) -> Result<String> {
        let program = parse_program(input).map_err(Error::Part2Error)?;
        let program = sort_program(program);
        Ok(total_distance(program))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let day = Day2::default();
        let result = day.part_1("roygbv").expect("failed case 1");
        assert_eq!(result, "11");
        let result = day.part_1("vbgyor").expect("failed case 2");
        assert_eq!(result, "30");
        let result = day.part_1("vvvvvv").expect("failed case 3");
        assert_eq!(result, "35");
    }

    #[test]
    fn test_sort_program() {
        let program = parse_program("vrvbvg").expect("failed to parse case 1");
        let result = sort_program(program);
        let expected = parse_program("rvvvbg").expect("failed to parse expected 1");
        assert_eq!(result, expected);
    }

    #[test]
    fn test_part_2() {
        let day = Day2::default();
        let result = day.part_2("vrvbvg").expect("failed case 1");
        assert_eq!(result, "33");
        let result = day.part_2("groovyyoyo").expect("failed case 2");
        assert_eq!(result, "55");
        let result = day.part_2("roygbvroygbvroygbv").expect("failed case 3");
        assert_eq!(result, "103");
    }
}
