advent_of_code::solution!(2);

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn parse(input: &str) -> Vec<char> {
    input.lines().next().unwrap().chars().collect()
}

pub fn get_distance(current: &char, next: &char) -> u32 {
    let curr_index = WAYPOINTS.iter().position(|&c| c == *current).unwrap() as isize;
    let next_index = WAYPOINTS.iter().position(|&c| c == *next).unwrap() as isize;

    let diff = next_index - curr_index;
    if diff == 0 {
        6
    } else if diff > 0 {
        diff as u32
    } else {
        (6 - diff.abs()) as u32
    }
}

pub fn get_total_distance(program: &[char]) -> u32 {
    let mut total_distance = 0;
    let mut current = 'r';

    for destination in program.iter() {
        total_distance += get_distance(&current, destination);
        current = *destination;
    }

    total_distance
}

pub fn part_one(input: &str) -> Option<u32> {
    let program = parse(input);

    Some(get_total_distance(&program))
}

pub fn reorder_program(program: &[char]) -> Vec<char> {
    let current = 'r';
    let mut furthest_value_counts = program.iter().filter(|c| **c == current).count();
    let mut new_program = ['r'].repeat(furthest_value_counts);
    let reversed_waypoints: Vec<&char> = WAYPOINTS.iter().rev().collect();

    for waypoint in reversed_waypoints.iter() {
        if waypoint == &&'r' {
            break;
        }
        furthest_value_counts = program.iter().filter(|c| c == waypoint).count();
        new_program.extend([*waypoint].repeat(furthest_value_counts));
    }

    new_program
}

pub fn part_two(input: &str) -> Option<u32> {
    let program = parse(input);
    let new_program = reorder_program(&program);

    Some(get_total_distance(&new_program))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(37));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(55));
    }
}
