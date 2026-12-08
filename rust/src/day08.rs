#![allow(unused)]

use core::hint::black_box;

use std::collections::HashMap;

static __INPUT: &str = include_str!("../../cpp/day08/input.txt");

fn part1() {
    let input: &str = black_box(__INPUT);
    let mut lines = input.lines();

    let line_1 = lines.next().unwrap();
    let line_2 = lines.next().unwrap();
    let line_3 = lines.next().unwrap();

    let mut seed: Vec<u8> = vec![];

    for &b in line_1.split_once(' ').unwrap().1.as_bytes() {
        seed.push(b);
    }

    let password_start: usize = line_2.split_once(": ").unwrap().1.parse().unwrap();
    let password_length: usize = line_3.split_once(": ").unwrap().1.parse().unwrap();

    // dbg!(seed, password_start, password_length);

    let mut string = seed;

    for n in 1.. {
        // dbg!(String::from_utf8(string.clone()));
        if string.len() >= password_start + password_length {
            break;
        }
        for i in (n..=(2 * n - 1)).rev() {
            dbg!(i);
            string.push(string[i - 1]);
        }
    }

    let pw =
        std::str::from_utf8(&string[(password_start - 1)..(password_start + password_length - 1)])
            .unwrap();
    println!("pw: {pw}");
}

fn part2() -> i32 {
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
