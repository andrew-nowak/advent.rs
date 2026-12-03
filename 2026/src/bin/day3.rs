use std::time::Instant;

use aoclib::{hset, Point};
use rustc_hash::FxHashSet;

fn run(data: &str) {
    let start = Instant::now();

    let mut trees = hset![];

    let width = data
        .bytes()
        .position(|b| b == b'\n')
        .expect("Failed to find line ending");

    for (i, b) in data.bytes().filter(|&b| b != b'\n').enumerate() {
        if b == b'#' {
            let x = (i % width) as i64;
            let y = (i / width) as i64;
            trees.insert(Point { x, y });
        }
    }

    let mut squares = 0;

    for tree in trees.iter() {
        for tree2 in trees.iter() {
            if tree.y == tree2.y && tree.x < tree2.x {
                let oy = tree.y + (tree2.x - tree.x);
                let t3 = Point { x: tree.x, y: oy };
                let t4 = Point { x: tree2.x, y: oy };
                if trees.contains(&t3) && trees.contains(&t4) {
                    squares += 1;
                }
            }
        }
    }

    let p1 = squares;

    println!("Part 1: {}", p1);

    let mut squares = hset![];

    for t1 in trees.iter() {
        for t2 in trees.iter() {
            if t1 == t2 {
                continue;
            }
            let dx = t2.x - t1.x;
            let dy = t2.y - t1.y;
            let t3 = Point {
                x: t1.x - dy,
                y: t1.y + dx,
            };
            let t4 = Point {
                x: t2.x - dy,
                y: t2.y + dx,
            };

            if trees.contains(&t3) && trees.contains(&t4) {
                let mut sq = vec![t1.clone(), t2.clone(), t3, t4];
                sq.sort();
                squares.insert(sq);
            }
        }
    }

    let p2 = squares.len();

    println!("Part 2: {}", p2);

    let end = Instant::now();
    println!("in {}μs", (end - start).as_micros());
}

fn main() {
    let example = "\
#######
#######
#######
#######
#######
#######
#######";

    let real = include_str!("../../in/3.txt").trim();

    println!("--- example ---");
    run(example);

    println!("--- real ---");
    run(real);
}
