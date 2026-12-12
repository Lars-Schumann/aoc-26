#![allow(unused)]

use core::hint::black_box;

use std::{
    collections::HashMap,
    fmt::{Display, Write},
};

static __INPUT: &str = include_str!("../../cpp/day11/input.txt");

fn part1() -> i64 {
    let input: &str = black_box(__INPUT);

    let mut acc: i64 = 2026;

    for line in input.lines() {
        let mut parts = line.split_ascii_whitespace();
        parts.next(); // "acc"
        parts.next(); // "="

        let acc_or_literal_1 = parts.next().unwrap();
        parts.next(); // "+" or "-";
        let acc_or_literal_2 = parts.next().unwrap();

        if parts.next() == Some("if") {
            parts.next(); // "acc"
            let ordering = parts.next().unwrap(); // "<" or ">"
            let comparison = parts.next().unwrap().parse::<i64>().unwrap();
            match ordering {
                "<" => {
                    if !(acc < comparison) {
                        continue;
                    }
                }
                ">" => {
                    if !(acc > comparison) {
                        continue;
                    }
                }
                _ => unreachable!(),
            }
        }

        match (acc_or_literal_1, acc_or_literal_2) {
            ("acc", num) => {
                let num = num.parse::<i64>().unwrap();
                acc = acc + num;
            }
            (num, "acc") => {
                let num = num.parse::<i64>().unwrap();
                acc = num - acc;
            }
            _ => unreachable!(),
        }
    }

    acc
}

fn part2() {}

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
