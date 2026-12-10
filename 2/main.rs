use advent_of_code_2026::println_timed;
use std::collections::HashMap;
use std::fs;

#[derive(PartialEq, Eq, Hash)]
struct Trip {
    source: char,
    destination: char,
}

pub fn main() {
    let path = "../inputs/2/input.txt";
    let plan = fs::read_to_string(path).expect("Failed to read input file.");
    let trimmed = plan.trim();

    println_timed(|| {
        let part_one = part_one(trimmed);
        print!("Part one: {part_one}");
    });

    println_timed(|| {
        let part_two = part_two(trimmed);
        print!("Part two: {part_two}");
    });
}

// Plan (part one): find the distance between each color and every other color.
//                  this can be represented by a map of {char, char} -> usize.
//                  then walk through the plan, adding the distance from each step to the next one.
fn build_distances(waypoints: &str) -> HashMap<Trip, usize> {
    let mut result: HashMap<Trip, usize> = HashMap::default();
    let chars: Vec<char> = waypoints.chars().collect();
    let len = chars.len();
    for (i, &source) in chars.iter().enumerate() {
        for (j, &destination) in chars.iter().enumerate() {
            result.insert(
                Trip {
                    source,
                    destination,
                },
                (j + len - i - 1) % len + 1,
            );
        }
    }
    result
}

fn part_one(plan: &str) -> usize {
    let distances = build_distances("roygbv");
    let mut result: usize = 0;
    let mut previous = 'r';
    for current in plan.chars() {
        let key = Trip {
            source: previous,
            destination: current,
        };
        result += distances
            .get(&key)
            .unwrap_or_else(|| panic!("Key not found: {previous}, {current}"));
        previous = current;
    }
    result
}

// Plan (part two): determine the optimal next letters for each letter.
//                  store a count of all future letters keyed on the letter name.
//                  for each letter in the input, find the first letter  in the optimal next letters
//                  for which the count is not 0. Reduce that letter's count by 1 and add it to the
//                  result.

// Returns a mapping of char -> count.
fn build_occurrences(plan: &str) -> HashMap<char, usize> {
    let mut result: HashMap<char, usize> = HashMap::new();
    for c in plan.chars() {
        *result.entry(c).or_default() += 1;
    }
    result
}

// Returns the optimal next letters, for each letter in `waypoints`.
fn build_optimal_next_letters(waypoints: &str) -> HashMap<char, Vec<char>> {
    let chars: Vec<char> = waypoints.chars().collect();
    let n = chars.len();
    let mut result = HashMap::new();

    for (i, &letter) in chars.iter().enumerate() {
        let order: Vec<char> = (0..n).map(|k| chars[(i + n - k) % n]).collect();
        result.insert(letter, order);
    }
    result
}

fn part_two(plan: &str) -> usize {
    let mut occurrences = build_occurrences(plan);
    let optimal_next_letters = build_optimal_next_letters("roygbv");
    let mut result: String = String::with_capacity(plan.len());

    let mut previous = 'r';
    for _ in plan.chars() {
        let next = optimal_next_letters[&previous]
            .iter()
            .copied()
            .find(|c| occurrences.get(c).is_some_and(|&n| n > 0))
            .expect("Out of letters.");

        result.push(next);
        *occurrences.get_mut(&next).unwrap() -= 1;
        previous = next;
    }
    part_one(&result)
}
