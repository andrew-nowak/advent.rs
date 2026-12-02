use std::time::Instant;

use aoclib::{MustParse, Tally};
use itertools::Itertools;

fn run(data: &str) {
    let start = Instant::now();

    let inventory = data.lines().map(|l| l.must_parse::<i32>()).tally();

    let inventory_ord = inventory.iter().sorted_by_key(|i| i.1);

    let top_three: i32 = inventory_ord
        .clone()
        .rev()
        .take(3)
        .map(|(&id, _)| id)
        .product();

    let p1 = top_three;

    println!("Part 1: {}", p1);

    let bot_three: i32 = inventory_ord.take(3).map(|(&id, _)| id).product();

    let p2 = bot_three;

    println!("Part 2: {}", p2);

    let end = Instant::now();
    println!("in {}μs", (end - start).as_micros());
}

fn main() {
    let example = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    let real = include_str!("../../in/1.txt").trim();

    println!("--- example ---");
    run(example);

    println!("--- real ---");
    run(real);
}
