//! Runs every day's solution and prints a table of how long each part took.
//!
//! Run with `cargo run --release` from the project root.

use advent_of_code_2026::{set_quiet, take_timings};
use std::time::Duration;

#[path = "1/main.rs"]
mod day1;
#[path = "2/main.rs"]
mod day2;
#[path = "3/main.rs"]
mod day3;
#[path = "4/main.rs"]
mod day4;
#[path = "5/main.rs"]
mod day5;
// Add day 6 here once 6/main.rs has a `pub fn main`.

const DAYS: [(u32, fn()); 5] = [
    (1, day1::main),
    (2, day2::main),
    (3, day3::main),
    (4, day4::main),
    (5, day5::main),
];

fn main() {
    set_quiet(true);

    let mut rows: Vec<(u32, Vec<Duration>)> = Vec::new();
    for (day, run) in DAYS {
        println!("=== Day {day}");
        run();
        let parts = take_timings()
            .into_iter()
            .map(|(_, elapsed)| elapsed)
            .collect();
        rows.push((day, parts));
        println!();
    }

    print_table(&rows);
}

fn print_table(rows: &[(u32, Vec<Duration>)]) {
    let fmt = |d: Option<&Duration>| d.map_or("-".to_string(), |d| format!("{d:.1?}"));

    println!("Day\tPart 1\tPart 2\tTotal");

    let mut grand_total = Duration::ZERO;
    for (day, parts) in rows {
        let total: Duration = parts.iter().sum();
        grand_total += total;
        println!(
            "{day}\t{}\t{}\t{}",
            fmt(parts.first()),
            fmt(parts.get(1)),
            fmt(Some(&total)),
        );
    }
    println!("All\t\t\t{}", fmt(Some(&grand_total)));
}
