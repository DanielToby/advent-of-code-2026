//! Runs every day's solution and prints a table of how long each part took.
//!
//! Run with `cargo run --release` from the project root.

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
#[path = "6/main.rs"]
mod day6;

#[path = "7/main.rs"]
mod day7;

const DAYS: [(u32, fn()); 7] = [
    (1, day1::main),
    (2, day2::main),
    (3, day3::main),
    (4, day4::main),
    (5, day5::main),
    (6, day6::main),
    (7, day7::main),
];

fn main() {
    for (day, main) in DAYS {
        println!("\x1b[1;4mDay {day}:\x1b[0m");
        main()
    }
}
