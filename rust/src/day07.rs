#![allow(unused)]

use core::hint::black_box;

use std::collections::HashMap;

static __INPUT: &str = include_str!("../../cpp/day07/input.txt");

#[derive(Debug)]
enum Unknown {
    Delta { x: i32, y: i32, from: String },
    Between(String, String),
}

fn part1() -> (i32, i32) {
    let input: &str = black_box(__INPUT);

    let mut knowns: HashMap<String, (i32, i32)> = HashMap::new();
    let mut unknowns: Vec<(String, Unknown)> = vec![];

    for line in input.lines() {
        let mut parts = line.split_ascii_whitespace();

        let name = parts.next().unwrap().to_owned();
        parts.next(); // "is"

        match parts.next().unwrap() {
            "at" => {
                let (x, y) = parts.next().unwrap().split_once(',').unwrap();
                let (x, y) = (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap());
                knowns.insert(name, (x, y));
            }
            "between" => {
                let a = parts.next().unwrap().to_owned();
                parts.next(); // "and"
                let b = parts.next().unwrap().to_owned();

                unknowns.push((name, Unknown::Between(a, b)));
            }
            delta => {
                let (x, y) = delta.split_once(',').unwrap();
                let (x, y) = (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap());

                parts.next(); // "from"
                let other_name = parts.next().unwrap().to_owned();

                unknowns.push((
                    name,
                    Unknown::Delta {
                        x,
                        y,
                        from: other_name,
                    },
                ));
            }
        }
    }

    // dbg!(&knowns);
    // dbg!(&unknowns);

    loop {
        let mut i = 0;
        while i < unknowns.len() {
            let unknown = &unknowns[i];

            match &unknown.1 {
                Unknown::Delta { x, y, from } => {
                    let Some(from_coords) = knowns.get(from) else {
                        i += 1;
                        continue;
                    };
                    let new_known = (from_coords.0 + x, from_coords.1 + y);
                    if unknown.0 == "SHOVEL" {
                        return new_known;
                    }
                    knowns.insert(unknown.0.clone(), new_known);
                    unknowns.swap_remove(i);
                }
                Unknown::Between(a, b) => {
                    let (Some(a_coords), Some(b_coords)) = (knowns.get(a), knowns.get(b)) else {
                        i += 1;
                        continue;
                    };
                    let new_known = ((a_coords.0 + b_coords.0) / 2, (a_coords.1 + b_coords.1) / 2);
                    if unknown.0 == "SHOVEL" {
                        return new_known;
                    }
                    knowns.insert(unknown.0.clone(), new_known);
                    unknowns.swap_remove(i);
                }
            }
        }
    }

    unreachable!();
}

fn part2() -> i32 {
    let input: &str = black_box(__INPUT);

    todo!();
}

#[cfg(test)]
mod test {
    use test::Bencher;

    #[test]
    fn part1() {
        dbg!(super::part1());
    }

    #[bench]
    fn bench_part1(b: &mut Bencher) {
        b.iter(super::part1);
    }

    #[test]
    fn part2() {
        dbg!(super::part2());
    }

    #[bench]
    fn bench_part2(b: &mut Bencher) {
        b.iter(super::part2);
    }

    #[bench]
    fn bench_both(b: &mut Bencher) {
        b.iter(super::part1);
        b.iter(super::part2);
    }
}
