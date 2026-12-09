use advent_of_code_2026::timed;
use std::fs;

pub fn main() {
    let path = "../inputs/4/input.txt";
    let content = fs::read_to_string(path).expect("Failed to read input file.");

    let part_one_answer = timed("Part one", || part_one(&content));
    println!("The answer to part one is {part_one_answer}");

    let part_two_answer = timed("Part two", || part_two(&content));
    println!("The answer to part two is {part_two_answer}");
}

// Plan (part one): The greedy approach involves starting from the ideal case (just one letter,
//                  repeating), repeating the pattern (single character) until an invalid character
//                  is identified. The pattern is called a "sample" because it comes from the
//                  beginning of the phrase. If a wildcard is present in the sample, jump right by
//                  l * n + offset, where l is the length of the pattern, n is the number of jumps,
//                  and offset is the position in the sample, until a character is found. If none is
//                  found, a random character can be used.
//                  As soon as the sample is determined to be invalid, add one character to it and
//                  repeat, until the sample is the same as the input phrase.

fn find_pattern(line: &str) -> String {
    assert!(!line.is_empty());
    // Traverse the input in blocks. For each block, visit each index in the sample and check that
    // block. Return as soon as an invalid char is found.
    for sample_size in 1..=line.len() {
        let line_chars: Vec<char> = line.chars().collect();

        // Fill in wildcards in the sample by skipping forward in `line` to the first char that
        // isn't a wildcard.
        let sample: Vec<char> = (0..sample_size)
            .map(|col| {
                line_chars[col..]
                    .iter()
                    .step_by(sample_size)
                    .copied()
                    .find(|&c| c != '?')
                    .unwrap_or('r')
            })
            .collect();

        let fits = line_chars
            .iter()
            .enumerate()
            .all(|(i, &c)| c == '?' || c == sample[i % sample_size]);

        if fits {
            return sample.into_iter().collect();
        }
    }
    unreachable!("a full-length sample always matches")
}

fn part_one(content: &str) -> usize {
    let lines: Vec<&str> = content.trim().split('\n').collect();

    let mut result: usize = 0;
    for line in lines {
        let pattern = find_pattern(line);
        result += pattern.len();
    }
    return result;
}

fn part_two(content: &str) -> usize {
    let line: String = content.trim().lines().collect();
    let pattern = find_pattern(&line);
    return pattern.len();
}
