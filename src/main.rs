use std::env;
use std::fs;
use std::process;

mod day01;
mod day02;
mod day03;
mod day04;

fn main() {
    let day: u32 = match env::args().nth(1).and_then(|arg| arg.parse().ok()) {
        Some(day) => day,
        None => {
            eprintln!("Usage: cargo run -- <day>   (e.g. cargo run -- 1)");
            process::exit(1);
        }
    };

    let path = format!("inputs/day{day:02}.txt");
    let input = match fs::read_to_string(&path) {
        Ok(input) => input,
        Err(err) => {
            eprintln!("Could not read {path}: {err}");
            eprintln!("Save your puzzle input there (it is git-ignored).");
            process::exit(1);
        }
    };

    // To add a day: create src/dayNN.rs, add `mod dayNN;` above, and add an arm here.
    let (part1, part2) = match day {
        1 => (day01::part1(&input), day01::part2(&input)),
        2 => (day02::part1(&input), day02::part2(&input)),
        3 => (day03::part1(&input), day03::part2(&input)),
        4 => (day04::part1(&input), day04::part2(&input)),
        _ => {
            eprintln!("Day {day} is not implemented yet");
            process::exit(1);
        }
    };

    println!("Day {day}");
    println!("  Part 1: {part1}");
    println!("  Part 2: {part2}");
}
