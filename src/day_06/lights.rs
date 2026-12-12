use crate::util::grid::Direction;
use crate::util::point_2d::Point2d;

use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub struct Lights {
    connections: HashMap<usize, HashSet<usize>>,
}

impl Lights {
    pub fn middle_light_id(&self) -> usize {
        let vec_grid = self.as_vec_grid();

        vec_grid
            .get(vec_grid.len() / 2)
            .and_then(|row| row.get(vec_grid.len() / 2))
            .copied()
            .unwrap()
    }

    fn as_vec_grid(&self) -> Vec<Vec<usize>> {
        let grid_size = self.connections.keys().count().isqrt();

        let mut grid = vec![vec![0; grid_size]; grid_size];

        let (top_left_corner_id, top_left_corner_connections) = self
            .connections
            .iter()
            .filter(|(_, connections)| connections.len() == 2)
            .min_by_key(|(id, _)| *id)
            .unwrap();

        let mut seen_ids: HashSet<usize> = HashSet::new();

        let mut current_location: Point2d<i32> = Point2d::new(0, 0);
        let mut current_direction = Direction::Up;
        let mut current_id = *top_left_corner_id;
        let mut current_id_connections = top_left_corner_connections;

        // Fill out edges first
        loop {
            let grid_value = grid
                .get_mut(usize::try_from(current_location.y).unwrap())
                .and_then(|row| row.get_mut(usize::try_from(current_location.x).unwrap()))
                .unwrap();

            if *grid_value != 0 {
                break;
            }

            *grid_value = current_id;

            seen_ids.insert(current_id);

            if current_id_connections.len() == 2 {
                current_direction = current_direction.turn_90_degrees_clockwise();
            }

            current_location += current_direction.as_offset();

            let next_id_info = current_id_connections
                .iter()
                .filter_map(|id| self.connections.get_key_value(id))
                .filter(|(id, connections)| (connections.len() != 4) && !seen_ids.contains(id))
                .map(|(id, connections)| (*id, connections))
                .min_by_key(|(id, _)| *id);

            if let Some((next_id, next_id_connections)) = next_id_info {
                (current_id, current_id_connections) = (next_id, next_id_connections);
            }
        }

        // Fill out the rest
        for row_index in 1..(grid_size - 1) {
            for col_index in 1..(grid_size - 1) {
                let id_above = grid
                    .get(row_index - 1)
                    .and_then(|row| row.get(col_index))
                    .copied()
                    .unwrap();

                let id_above_connections = self.connections.get(&id_above).unwrap();

                let id_to_the_left = grid
                    .get(row_index)
                    .and_then(|row| row.get(col_index - 1))
                    .copied()
                    .unwrap();

                let id_to_the_left_connections = self.connections.get(&id_to_the_left).unwrap();

                let grid_value = grid
                    .get_mut(row_index)
                    .and_then(|row| row.get_mut(col_index))
                    .unwrap();

                *grid_value = id_above_connections
                    .intersection(id_to_the_left_connections)
                    .find(|id| !seen_ids.contains(id))
                    .copied()
                    .unwrap();

                seen_ids.insert(*grid_value);
            }
        }

        grid
    }

    pub fn id_locations_oriented_around(
        &self,
        set_id_locations: &HashMap<usize, Point2d<i32>>,
    ) -> HashMap<usize, Point2d<i32>> {
        let grid = self.as_vec_grid();

        let mut set_id_location_diffs: HashMap<(usize, usize), Point2d<i32>> = HashMap::new();

        for (first_id, first_id_loc) in set_id_locations {
            for (second_id, second_id_loc) in set_id_locations {
                if first_id == second_id {
                    continue;
                }

                if set_id_location_diffs.contains_key(&(*first_id, *second_id)) {
                    continue;
                }

                if set_id_location_diffs.contains_key(&(*second_id, *first_id)) {
                    continue;
                }

                set_id_location_diffs
                    .insert((*first_id, *second_id), *second_id_loc - *first_id_loc);
            }
        }

        let grid_length = grid.len();
        let mut temp_grid: Vec<Vec<usize>> = grid.clone();

        for _ in 0..4 {
            if Self::has_required_diffs(&temp_grid, &set_id_location_diffs) {
                break;
            }

            // transpose
            temp_grid = (0..grid_length)
                .map(|col_index| {
                    temp_grid
                        .iter()
                        .filter_map(|row| row.get(col_index))
                        .copied()
                        .collect()
                })
                .collect();

            if Self::has_required_diffs(&temp_grid, &set_id_location_diffs) {
                break;
            }

            // reverse (transpose + revers == 90deg rotation clockwise)
            temp_grid = temp_grid
                .iter()
                .map(|row| row.iter().rev().copied().collect())
                .collect();
        }

        let mut id_grid_locations: HashMap<usize, Point2d<i32>> = HashMap::new();

        for (row_index, row) in temp_grid.iter().enumerate() {
            for (col_index, id) in row.iter().enumerate() {
                id_grid_locations.insert(
                    *id,
                    Point2d::new(
                        i32::try_from(col_index).unwrap(),
                        i32::try_from(row_index).unwrap(),
                    ),
                );
            }
        }

        let (set_id, set_id_location) = set_id_locations.iter().next().unwrap();

        let relative_set_id_location = id_grid_locations.get(set_id).unwrap();

        let offset = *set_id_location - *relative_set_id_location;

        for location in id_grid_locations.values_mut() {
            *location += offset;
        }

        id_grid_locations
    }

    fn has_required_diffs(
        grid: &[Vec<usize>],
        set_id_location_diffs: &HashMap<(usize, usize), Point2d<i32>>,
    ) -> bool {
        let mut id_grid_locations: HashMap<usize, Point2d<i32>> = HashMap::new();

        for (row_index, row) in grid.iter().enumerate() {
            for (col_index, id) in row.iter().enumerate() {
                id_grid_locations.insert(
                    *id,
                    Point2d::new(
                        i32::try_from(col_index).unwrap(),
                        i32::try_from(row_index).unwrap(),
                    ),
                );
            }
        }

        let mut has_required_diffs = true;

        for ((first_id, second_id), required_diff) in set_id_location_diffs {
            let actual_diff = id_grid_locations.get(second_id).copied().unwrap()
                - id_grid_locations.get(first_id).copied().unwrap();

            has_required_diffs &= actual_diff == *required_diff;
        }

        has_required_diffs
    }
}

impl<const N: usize> From<&[&str; N]> for Lights {
    fn from(input: &[&str; N]) -> Self {
        Lights::from(input.as_slice())
    }
}

impl From<&[&str]> for Lights {
    fn from(input: &[&str]) -> Self {
        let input_strings: Vec<String> = input.iter().map(ToString::to_string).collect();

        Lights::from(input_strings.as_slice())
    }
}

impl From<&[String]> for Lights {
    fn from(input: &[String]) -> Self {
        let mut connections_map: HashMap<usize, HashSet<usize>> = HashMap::new();

        for line in input {
            let ids: Vec<usize> = line
                .split(['-', ','])
                .filter_map(|s| s.parse().ok())
                .collect();

            if let Some((first, connections)) = ids.split_first() {
                for connection in connections {
                    connections_map
                        .entry(*first)
                        .and_modify(|set| {
                            set.insert(*connection);
                        })
                        .or_insert(HashSet::from([*connection]));

                    connections_map
                        .entry(*connection)
                        .and_modify(|set| {
                            set.insert(*first);
                        })
                        .or_insert(HashSet::from([*first]));
                }
            }
        }

        Lights {
            connections: connections_map,
        }
    }
}

impl fmt::Display for Lights {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let vec_grid = self.as_vec_grid();

        let vec_grid_as_string: Vec<String> = vec_grid
            .iter()
            .map(|row| format!("{row:04?}"))
            .collect::<Vec<String>>();

        let row_string_length = vec_grid_as_string.first().map_or(0, String::len);

        let border = "=".repeat(row_string_length);

        write!(f, "{border}\n{}\n{border}\n", vec_grid_as_string.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lights_from_slice() {
        let expected_map = HashMap::from([
            (1, HashSet::from([3, 4, 6])),
            (2, HashSet::from([5, 9])),
            (3, HashSet::from([1, 8])),
            (4, HashSet::from([1, 9])),
            (5, HashSet::from([2, 6, 7])),
            (6, HashSet::from([1, 5, 8, 9])),
            (7, HashSet::from([5, 8])),
            (8, HashSet::from([3, 6, 7])),
            (9, HashSet::from([2, 4, 6])),
        ]);

        let result = Lights::from(&["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"]);

        assert_eq!(
            result,
            Lights {
                connections: expected_map
            }
        );
    }

    #[test]
    fn test_lights_as_vec_grid() {
        let lights = Lights::from(&["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"]);

        let expected = vec![vec![2, 5, 7], vec![9, 6, 8], vec![4, 1, 3]];

        let result = lights.as_vec_grid();

        assert_eq!(result, expected);
    }

    #[test]
    fn test_lights_id_locations_oriented_around() {
        let lights = Lights::from(&["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"]);

        let set_id_locations = HashMap::from([
            (1, Point2d::new(11, 20)),
            (2, Point2d::new(10, 22)),
            (3, Point2d::new(12, 20)),
        ]);

        let expected = HashMap::from([
            (4, Point2d::new(10, 20)),
            (1, Point2d::new(11, 20)),
            (3, Point2d::new(12, 20)),
            (9, Point2d::new(10, 21)),
            (6, Point2d::new(11, 21)),
            (8, Point2d::new(12, 21)),
            (2, Point2d::new(10, 22)),
            (5, Point2d::new(11, 22)),
            (7, Point2d::new(12, 22)),
        ]);

        let result = lights.id_locations_oriented_around(&set_id_locations);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_lights_middle_light_id() {
        let lights = Lights::from(&["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"]);

        assert_eq!(lights.middle_light_id(), 6);
    }
}
