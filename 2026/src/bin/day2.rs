use std::time::Instant;

use itertools::Itertools;

fn i(ch: &char) -> i32 {
    match ch {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("aa"),
    }
}

fn calc_dist(cs: impl Iterator<Item = char>) -> i32 {
    cs.fold(0, |loc, inst| {
        let step = (i(&inst) - (loc % 6) + 6) % 6;
        loc + (if step == 0 { 6 } else { step })
    })
}

fn run(data: &str) {
    let start = Instant::now();

    let dist = calc_dist(data.trim().chars());

    println!("Part 1: {}", dist);

    let ordered = data.chars().sorted_by_key(i).rev();
    let p2 = calc_dist(ordered);

    println!("Part 2: {}", p2);

    // skip the sorting: if sorted for max distance, we will do n-1 loops; then just have to find
    // how many steps past `r` we will finish
    let p2v2 = (data.len() as i32 -1) * 6 + (data.chars().map(|c| i(&c)).min().unwrap());
    println!("Part 2 v2: {}", p2v2);

    let end = Instant::now();
    println!("in {}μs", (end - start).as_micros());
}

fn main() {
    let example = "rvy";

    let real = include_str!("../../in/2.txt").trim();

    println!("--- example ---");
    run(example);

    println!("--- real ---");
    run(real);
}
