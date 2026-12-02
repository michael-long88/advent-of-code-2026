use std::collections::{HashMap, HashSet};

advent_of_code::solution!(1);

pub fn parse(input: &str) -> Vec<u32> {
    input
        .split("\n")
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().unwrap())
        .collect()
}

pub fn get_counts(nums: &[u32]) -> HashMap<u32, u32> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    let unique_vals = nums.iter().collect::<HashSet<&u32>>();
    for num in unique_vals.iter() {
        if counts.contains_key(num) {
            continue;
        }
        counts.insert(**num, nums.iter().filter(|n| n == num).count() as u32);
    }

    counts
}

pub fn part_one(input: &str) -> Option<u32> {
    let nums = parse(input);
    let mut counts = get_counts(&nums);
    let mut top3_values: Vec<u32> = Vec::new();
    for _ in 0..3 {
        let key_with_max_value = counts
            .iter()
            .max_by_key(|entry| entry.1)
            .map(|(&key, _)| key)
            .unwrap();
        top3_values.push(key_with_max_value);
        counts.remove(&key_with_max_value);
    }

    Some(top3_values.iter().product::<u32>())
}

pub fn part_two(input: &str) -> Option<u32> {
    let nums = parse(input);
    let mut counts = get_counts(&nums);
    let mut top3_values: Vec<u32> = Vec::new();
    for _ in 0..3 {
        let key_with_max_value = counts
            .iter()
            .min_by_key(|entry| entry.1)
            .map(|(&key, _)| key)
            .unwrap();
        top3_values.push(key_with_max_value);
        counts.remove(&key_with_max_value);
    }

    Some(top3_values.iter().product::<u32>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
