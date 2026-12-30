use puzzle::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, mem, result,
};

#[derive(Default)]
pub struct Day6;

impl fmt::Display for Day6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "December 6th")
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Position {
    x: i32,
    y: i32,
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { x, y } = self;
        write!(f, "{x},{y}")
    }
}

#[derive(Clone, Default, Debug)]
struct Light {
    id: u32,
    connections: BTreeSet<u32>,
}

impl fmt::Display for Light {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            id, connections, ..
        } = self;
        write!(f, "{id}-")?;
        let mut separator = "";
        for id in connections {
            write!(f, "{separator}{id}")?;
            separator = ","
        }
        Ok(())
    }
}

impl TryFrom<&str> for Light {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        let segments: Vec<_> = value.split('-').collect();
        Ok(match segments.as_slice() {
            [id, connections] => {
                let id = id.parse().map_err(|_| format!("Unrecognized id: {id}"))?;
                let connections = connections
                    .split(',')
                    .map(|id| {
                        id.parse()
                            .map_err(|_| format!("Unrecognized connection: {id}"))
                    })
                    .collect::<result::Result<_, _>>()?;

                Self { id, connections }
            }
            _ => return Err(format!("Unrecognized instruction: {value}")),
        })
    }
}

#[derive(Clone, Default, Debug)]
struct Grid(BTreeMap<u32, (BTreeSet<u32>, Option<Position>)>);

impl Grid {
    fn add(&mut self, light: Light) {
        {
            let entry = self.0.entry(light.id);
            let entry = entry.or_default();
            entry.0.extend(light.connections.iter().copied());
        }
        for id in light.connections {
            self.0.entry(id).or_default().0.insert(light.id);
        }
    }

    fn corners(&self) -> impl Iterator<Item = u32> {
        self.0.iter().filter_map(|(&id, (connections, _))| {
            if connections.len() == 2 {
                Some(id)
            } else {
                None
            }
        })
    }

    fn edges(&self) -> impl Iterator<Item = u32> {
        self.0.iter().filter_map(|(&id, (connections, _))| {
            if connections.len() == 3 {
                Some(id)
            } else {
                None
            }
        })
    }

    fn center(&self) -> result::Result<Light, String> {
        let mut edges: BTreeSet<_> = self.edges().collect();
        let mut middle: BTreeMap<_, _> = self
            .0
            .iter()
            .filter_map(|(&id, (connections, _))| {
                if connections.len() == 4 {
                    Some((id, connections))
                } else {
                    None
                }
            })
            .collect();

        loop {
            match middle.len() {
                0 | 1 => {
                    let (id, connections) = middle
                        .into_iter()
                        .next()
                        .ok_or_else(|| String::from("No center light"))?;
                    break Ok(Light {
                        id,
                        connections: connections.clone(),
                    });
                }
                _ => {
                    edges = middle
                        .iter()
                        .filter_map(|(&id, connections)| {
                            if connections.iter().any(|id| edges.contains(id)) {
                                Some(id)
                            } else {
                                None
                            }
                        })
                        .collect();
                    middle.retain(|id, _| !edges.contains(id));
                }
            }
        }
    }

    fn fill_positions(&mut self) -> result::Result<(), String> {
        // Pick the starting corner, and walk around the outside assigning positions based on the lowest
        // ID value around the edges. Once we know where the reference points are in this initial grid,
        // we can figure out where any other light should go.
        let mut corners: BTreeSet<_> = self.corners().collect();
        let mut edges: BTreeSet<_> = self.edges().collect();
        let mut first_edge: Vec<u32> = Vec::with_capacity(edges.len() / 4);
        let mut second_edge: Vec<u32> = Vec::with_capacity(edges.len() / 4);
        let mut third_edge: Vec<u32> = Vec::with_capacity(edges.len() / 4);
        let mut fourth_edge: Vec<u32> = Vec::with_capacity(edges.len() / 4);
        let mut visited: BTreeSet<u32> = Default::default();
        let mut position = Position { x: 0, y: 0 };
        let mut current = corners
            .first()
            .copied()
            .ok_or_else(|| String::from("No starting corner: ({position:?})"))?;
        self.0
            .get_mut(&current)
            .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
            .1 = Some(position);

        'edges: loop {
            visited.insert(current);
            while let Some(next) = self.0.get(&current).and_then(|entry| {
                entry
                    .0
                    .iter()
                    .filter(|id| !visited.contains(&id) && edges.contains(&id))
                    .copied()
                    .next()
            }) {
                position.x += 1;
                current = next;
                self.0
                    .get_mut(&current)
                    .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
                    .1 = Some(position);
                visited.insert(current);
                first_edge.push(current);
            }

            position.x += 1;
            current = self
                .0
                .get(&current)
                .and_then(|entry| {
                    entry
                        .0
                        .iter()
                        .filter(|id| !visited.contains(&id) && corners.contains(&id))
                        .copied()
                        .next()
                })
                .ok_or_else(|| format!("Second corner not found: {position:?}"))?;
            self.0
                .get_mut(&current)
                .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
                .1 = Some(position);
            visited.insert(current);
            while let Some(next) = self.0.get(&current).and_then(|entry| {
                entry
                    .0
                    .iter()
                    .filter(|id| !visited.contains(&id) && edges.contains(&id))
                    .copied()
                    .next()
            }) {
                position.y += 1;
                current = next;
                self.0
                    .get_mut(&current)
                    .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
                    .1 = Some(position);
                visited.insert(current);
                second_edge.push(current);
            }

            position.y += 1;
            current = self
                .0
                .get(&current)
                .and_then(|entry| {
                    entry
                        .0
                        .iter()
                        .filter(|id| !visited.contains(&id) && corners.contains(&id))
                        .copied()
                        .next()
                })
                .ok_or_else(|| format!("Third corner not found: {position:?}"))?;
            self.0
                .get_mut(&current)
                .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
                .1 = Some(position);
            visited.insert(current);
            while let Some(next) = self.0.get(&current).and_then(|entry| {
                entry
                    .0
                    .iter()
                    .filter(|id| !visited.contains(&id) && edges.contains(&id))
                    .copied()
                    .next()
            }) {
                position.x -= 1;
                current = next;
                self.0
                    .get_mut(&current)
                    .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
                    .1 = Some(position);
                visited.insert(current);
                third_edge.push(current);
            }

            position.x -= 1;
            current = self
                .0
                .get(&current)
                .and_then(|entry| {
                    entry
                        .0
                        .iter()
                        .filter(|id| !visited.contains(&id) && corners.contains(&id))
                        .copied()
                        .next()
                })
                .ok_or_else(|| format!("Fourth corner not found: {position:?}"))?;
            self.0
                .get_mut(&current)
                .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
                .1 = Some(position);
            visited.insert(current);
            while let Some(next) = self.0.get(&current).and_then(|entry| {
                entry
                    .0
                    .iter()
                    .filter(|id| !visited.contains(&id) && edges.contains(&id))
                    .copied()
                    .next()
            }) {
                position.y -= 1;
                current = next;
                self.0
                    .get_mut(&current)
                    .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
                    .1 = Some(position);
                visited.insert(current);
                fourth_edge.push(current);
            }

            position.x += 1;

            corners.clear();
            edges.clear();

            for (id, (connections, _)) in self.0.iter().filter(|(id, _)| !visited.contains(id)) {
                match connections.iter().filter(|id| visited.contains(id)).count() {
                    4 => {
                        // We've reached the center.
                        current = *id;
                        break 'edges;
                    }
                    2 => {
                        corners.insert(*id);
                    }
                    1 => {
                        edges.insert(*id);
                    }
                    _ => {}
                }
            }

            first_edge.clear();
            second_edge.clear();
            third_edge.clear();
            fourth_edge.clear();

            current = self
                .0
                .get(&current)
                .and_then(|entry| {
                    entry
                        .0
                        .iter()
                        .filter(|id| !visited.contains(&id))
                        .copied()
                        .next()
                })
                .ok_or_else(|| format!("Inner corner not found: {position:?}"))?;
        }

        self.0
            .get_mut(&current)
            .ok_or_else(|| format!("Light not found: {current} ({position:?})"))?
            .1 = Some(position);

        Ok(())
    }

    fn place_lights(&mut self, lights: &[Position]) -> result::Result<(), String> {
        self.fill_positions()?;

        if lights.len() < 2 {
            return Ok(());
        }

        let light_count = lights.len();
        let light_count =
            u32::try_from(light_count).map_err(|_| format!("Overflowed lights: {light_count}"))?;
        let mut initial: Vec<_> = (1..=light_count)
            .into_iter()
            .map(|id| {
                self.0
                    .get(&id)
                    .and_then(|(_, position)| *position)
                    .ok_or_else(|| format!("Initial position not found: {id}"))
            })
            .collect::<result::Result<_, String>>()?;

        if (0..lights.len()).into_iter().all(|id| {
            (0..lights.len()).into_iter().all(|next| {
                id == next
                    || initial[next].x.abs_diff(initial[id].x)
                        == lights[next].y.abs_diff(lights[id].y)
                        && initial[next].y.abs_diff(initial[id].y)
                            == lights[next].x.abs_diff(lights[id].x)
            })
        }) {
            // The x and y coordinates seem to be swapped/rotated.
            for position in self
                .0
                .iter_mut()
                .filter_map(|(_, (_, position))| position.as_mut())
            {
                mem::swap(&mut position.x, &mut position.y);
            }

            for position in initial.iter_mut() {
                mem::swap(&mut position.x, &mut position.y);
            }
        }

        let invert_x = initial[1].x - initial[0].x == lights[0].x - lights[1].x;
        let invert_y = initial[1].y - initial[0].y == lights[0].y - lights[1].y;

        if invert_x || invert_y {
            for position in self
                .0
                .iter_mut()
                .filter_map(|(_, (_, position))| position.as_mut())
            {
                if invert_x {
                    position.x = -position.x;
                }
                if invert_y {
                    position.y = -position.y;
                }
            }

            for position in initial.iter_mut() {
                if invert_x {
                    position.x = -position.x;
                }
                if invert_y {
                    position.y = -position.y;
                }
            }
        }

        let diff_x = lights[0].x - initial[0].x;
        let diff_y = lights[0].y - initial[0].y;

        for position in self
            .0
            .iter_mut()
            .filter_map(|(_, (_, position))| position.as_mut())
        {
            position.x += diff_x;
            position.y += diff_y;
        }

        Ok(())
    }

    fn find_light(&self, id: u32) -> result::Result<Position, String> {
        self.0
            .get(&id)
            .ok_or_else(|| format!("Unrecognized light: {id}"))?
            .1
            .clone()
            .ok_or_else(|| format!("Unknown position: {id}"))
    }
}

impl TryFrom<&str> for Grid {
    type Error = String;

    fn try_from(value: &str) -> result::Result<Self, Self::Error> {
        let lights: Vec<_> = value
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.is_empty() {
                    None
                } else {
                    Some(Light::try_from(line))
                }
            })
            .collect::<result::Result<_, _>>()?;
        let mut grid = Self::default();
        for light in lights {
            grid.add(light);
        }
        Ok(grid)
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (id, (connections, _)) in self.0.iter() {
            write!(f, "{id}-")?;
            let mut separator = "";
            for id in connections {
                write!(f, "{separator}{id}")?;
                separator = ","
            }
            writeln!(f, "")?;
        }
        Ok(())
    }
}

impl Day for Day6 {
    fn part_1(&self, input: &str) -> Result<String> {
        let center = Grid::try_from(input)
            .and_then(|grid| grid.center())
            .map_err(Error::Part1Error)?;
        Ok(center.id.to_string())
    }

    fn part_2(&self, input: &str) -> Result<String> {
        let mut grid = Grid::try_from(input).map_err(Error::Part2Error)?;
        grid.place_lights(&[
            Position { x: 47, y: 30 },
            Position { x: 29, y: 59 },
            Position { x: 56, y: 35 },
        ])
        .map_err(Error::Part2Error)?;
        let result = grid.find_light(2026).map_err(Error::Part2Error)?;
        Ok(result.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_parse() {
        let grid = Grid::try_from(
            r#"
                7-8
                6-9,8
                1-4,6
                5-7,6,2
                9-2,4
                3-1
                8-3
            "#,
        )
        .expect("failed to parse grid");
        assert_eq!(
            grid.to_string(),
            r#"1-3,4,6
2-5,9
3-1,8
4-1,9
5-2,6,7
6-1,5,8,9
7-5,8
8-3,6,7
9-2,4,6
"#
        )
    }

    #[test]
    fn test_center() {
        let grid = Grid::try_from(
            r#"
                7-8
                6-9,8
                1-4,6
                5-7,6,2
                9-2,4
                3-1
                8-3
            "#,
        )
        .expect("failed to parse grid");
        let center = grid.center().expect("test case failed");
        assert_eq!(center.id, 6);
        assert_eq!(center.connections.len(), 4);
    }

    #[test]
    fn test_part_1() {
        let day = Day6::default();
        let result = day
            .part_1(
                r#"
                    7-8
                    6-9,8
                    1-4,6
                    5-7,6,2
                    9-2,4
                    3-1
                    8-3
            "#,
            )
            .expect("test case failed");
        assert_eq!(result, "6");
    }

    #[test]
    fn test_part_2() {
        let mut grid = Grid::try_from(
            r#"
                7-8
                6-9,8
                1-4,6
                5-7,6,2
                9-2,4
                3-1
                8-3
            "#,
        )
        .expect("failed to parse grid");
        grid.place_lights(&[
            Position { x: 11, y: 20 },
            Position { x: 10, y: 22 },
            Position { x: 12, y: 20 },
        ])
        .expect("place_lights failed");
        eprintln!("Grid: {grid:?}");
        assert_eq!(grid.0[&1].1, Some(Position { x: 11, y: 20 }));
        assert_eq!(grid.0[&2].1, Some(Position { x: 10, y: 22 }));
        assert_eq!(grid.0[&3].1, Some(Position { x: 12, y: 20 }));

        let result = grid.find_light(7).expect("find failed");
        assert_eq!(result, Position { x: 12, y: 22 });
        assert_eq!(result.to_string(), "12,22");
    }
}
