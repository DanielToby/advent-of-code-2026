use advent_of_code_2026::timed;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;

pub fn main() {
    let nums = read_nums("../inputs/1/input.txt");
    let occurrences = count_occurrences(&nums);
    assert!(occurrences.len() > 2);

    let descending_answer = timed("Part one", || {
        let descending_keys =
            keys_in_value_order(occurrences.clone(), |(num_a, count_a), (num_b, count_b)| {
                count_b.cmp(count_a).then(num_a.cmp(num_b))
            });
        descending_keys[0] * descending_keys[1] * descending_keys[2]
    });
    println!("The product of the three most common values is: {descending_answer}");

    let ascending_answer = timed("Part two", || {
        let ascending_keys =
            keys_in_value_order(occurrences, |(num_a, count_a), (num_b, count_b)| {
                count_a.cmp(count_b).then(num_b.cmp(num_a))
            });
        ascending_keys[0] * ascending_keys[1] * ascending_keys[2]
    });
    println!("The product of the three least common values is: {ascending_answer}");
}

fn keys_in_value_order<F>(num_to_occurrences: HashMap<i32, usize>, cmp: F) -> Vec<i32>
where
    F: Fn(&(i32, usize), &(i32, usize)) -> Ordering,
{
    let mut pairs: Vec<(i32, usize)> = num_to_occurrences.into_iter().collect();
    pairs.sort_by(cmp);
    pairs.into_iter().map(|(num, _)| num).collect()
}

fn count_occurrences(nums: &[i32]) -> HashMap<i32, usize> {
    let mut counts = HashMap::new();
    for &num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }
    counts
}

fn read_nums(path: &str) -> Vec<i32> {
    let contents = fs::read_to_string(path).expect("Failed to read input file.");
    contents
        .lines()
        .filter(|ln| !ln.is_empty())
        .map(|ln| {
            ln.parse::<i32>()
                .unwrap_or_else(|e| panic!("Invalid input {ln:?}: {e}"))
        })
        .collect()
}
