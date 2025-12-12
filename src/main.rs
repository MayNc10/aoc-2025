use std::fs::read_to_string;

use aoc_2025::day1::{day1p1, day1p2};

fn main() {
    day1p2(&read_to_string("./input/day1.txt").unwrap());
}
