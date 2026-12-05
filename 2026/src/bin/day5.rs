use std::time::Instant;

use aoclib::{hset, MustParse};
use itertools::{repeat_n, Itertools};

use rustc_hash::FxHashSet;

fn press_button(btn: &str, screen: u32) -> u32 {
    let btn_v = btn.bytes().collect_vec();
    if btn == "[oct]" {
        format!("{:o}", screen).must_parse()
    } else if btn == "[bksp]" {
        screen / 10
    } else if btn_v[1] == b'*' {
        // [*9]
        screen * (btn_v[2] - b'0') as u32
    } else if btn_v[1] == b'/' {
        // [/9]
        screen / (btn_v[2] - b'0') as u32
    } else if btn.len() == 3 {
        // [9]
        (screen * 10) + (btn_v[1] - b'0') as u32
    } else if btn_v[2] == b'-' && btn_v[3] == b'>' {
        // [9->9]
        let f = str::from_utf8(&btn_v[1..=1]).unwrap();
        let t = str::from_utf8(&btn_v[4..=4]).unwrap();
        screen.to_string().replace(&f, &t).must_parse()
    } else {
        todo!()
    }
}

fn run(data: &str) {
    let start = Instant::now();

    let btns = data.split(" ").collect_vec();

    let mut btn_combos = btns.clone().into_iter().map(|b| vec![b]).collect_vec();

    for i in 2..=3 {
        let mut t = repeat_n(btns.clone().into_iter(), i)
            .multi_cartesian_product()
            .collect_vec();
        btn_combos.append(&mut t);
    }

    let mut seen_screens_p1 = hset!(0);

    for combo in btn_combos.iter() {
        let final_screen = combo
            .iter()
            .fold(0, |screen, btn| press_button(btn, screen));
        // println!("{} <== {:?}", final_screen, combo);
        seen_screens_p1.insert(final_screen);
    }

    let p1: u32 = seen_screens_p1.iter().sum();

    println!("Part 1: {}", p1);

    let mut q = vec![0];

    let mut seen_screens_p2 = hset![];

    while let Some(screen) = q.pop() {
        // skip if this screen has been seen before.
        if !seen_screens_p2.insert(screen) {
            continue;
        }

        btns.iter()
            .map(|b| press_button(b, screen))
            .filter(|new_screen| *new_screen <= 9999 && !seen_screens_p2.contains(new_screen))
            .for_each(|new_screen| q.push(new_screen));
    }

    let p2: u32 = seen_screens_p2.iter().sum();

    println!("Part 2: {}", p2);

    let end = Instant::now();
    println!("in {}μs", (end - start).as_micros());
}

fn main() {
    let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    let real = include_str!("../../in/5.txt").trim();

    println!("--- example ---");
    run(example);

    println!("--- real ---");
    run(real);
}
