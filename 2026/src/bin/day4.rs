use std::time::Instant;

use itertools::Itertools;

fn chunks_compatible(barcode: &str, chunk_size: &usize) -> bool {
    let chunks = barcode.bytes().chunks(*chunk_size);
    let mut set = vec![b'?'; *chunk_size];

    for chunk in &chunks {
        for (i, b) in chunk.enumerate() {
            if b == b'?' {
                continue;
            } else if set[i] != b && set[i] != b'?' {
                return false;
            } else {
                set[i] = b;
            }
        }
    }
    true
}
fn run(data: &str) {
    let start = Instant::now();

    let mut p1 = 0;

    for barcode in data.lines() {
        p1 += (1..=barcode.len())
            .find(|s| chunks_compatible(barcode, s))
            .expect("Should have completed....");
    }

    println!("Part 1: {}", p1);

    let p2_barcode = data.replace("\n", "");

    let p2 = (1..=p2_barcode.len())
        .find(|s| chunks_compatible(&p2_barcode, s))
        .expect("should have completed...");

    println!("Part 2: {}", p2);

    let end = Instant::now();
    println!("in {}μs", (end - start).as_micros());
}

fn main() {
    let example = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    let real = include_str!("../../in/4.txt").trim();

    println!("--- example ---");
    run(example);

    println!("--- real ---");
    run(real);
}
