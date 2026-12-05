#![allow(unused)]

use core::hint::black_box;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use rayon::prelude::*;

use crate::day05::Button::Append;

static __INPUT: &[u8] = include_bytes!("../../cpp/day05/input.txt");

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace { from: u32, to: u32 },
    Oct,
    Bksp,
}

fn apply_button_press_p1(button: Button, display: u32) -> u32 {
    match button {
        Append(num) => display * 10 + num,
        Button::Multiply(num) => display * num,
        Button::Divide(num) => display / num,
        Button::Replace { from, to } => {
            let mut display_string = display.to_string();
            display_string
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap()
        }
        Button::Oct => octalify(display),
        Button::Bksp => display / 10,
    }
}

fn apply_button_press_p2(button: Button, display: u32) -> u32 {
    let new_display = apply_button_press_p1(button, display);

    if new_display <= 9999 {
        new_display
    } else {
        display
    }
}

fn octalify(num: u32) -> u32 {
    const fn octalify(mut num: usize) -> u16 {
        let mut octal = 0;
        let mut place = 1;

        while num > 0 {
            octal += (num % 8) * place;
            place *= 10;
            num /= 8;
        }

        octal as u16
    }
    static LUT: [u16; 10_000] = core::array::from_fn(octalify);

    LUT[num as usize] as u32
}

fn parse_input(input: &[u8]) -> Vec<Button> {
    input
        .split(|&b| b == b' ')
        .map(|button| &button[1..button.len() - 1])
        .map(|button| match button {
            b"oct" => Button::Oct,
            b"bksp" => Button::Bksp,
            [b'*', num] => Button::Multiply((num - b'0') as u32),
            [b'/', num] => Button::Divide((num - b'0') as u32),
            [num] => Button::Append((num - b'0') as u32),
            [from, b'-', b'>', to] => Button::Replace {
                from: (from - b'0') as u32,
                to: (to - b'0') as u32,
            },
            _ => unreachable!(),
        })
        .collect()
}

fn part1() -> u32 {
    let input: &[u8] = black_box(__INPUT);

    let buttons: Vec<Button> = parse_input(input);
    let buttons_no_bksp: Vec<Button> = buttons
        .clone()
        .into_iter()
        .filter(|&b| b != Button::Bksp)
        .collect();
    //dbg!(buttons);

    let mut reachable: Vec<u32> = Vec::with_capacity(10_000);

    for b1 in &buttons_no_bksp {
        reachable.push(apply_button_press_p1(*b1, 0));
        for b2 in &buttons_no_bksp {
            reachable.push(apply_button_press_p1(*b2, apply_button_press_p1(*b1, 0)));
            for b3 in &buttons {
                reachable.push(apply_button_press_p1(
                    *b3,
                    apply_button_press_p1(*b2, apply_button_press_p1(*b1, 0)),
                ));
            }
        }
    }

    reachable.sort_unstable();
    reachable.dedup();

    reachable.iter().sum()
}

fn part2() -> i32 {
    let input: &[u8] = black_box(__INPUT);

    let buttons: Vec<Button> = parse_input(input);

    let reachable_bitset: [AtomicBool; 10_000] = [const { AtomicBool::new(false) }; _];
    reachable_bitset[0].store(true, Relaxed);

    let mut newly_reached_nums: Vec<u32> = vec![0];

    while !newly_reached_nums.is_empty() {
        newly_reached_nums = newly_reached_nums
            .par_iter()
            .with_min_len(64)
            .flat_map_iter(|&num| {
                buttons
                    .iter()
                    .map(move |&button| apply_button_press_p2(button, num))
                    // only 1 thread should bring a newly reached num into the next iteration
                    .filter(|&new_reachable| {
                        !reachable_bitset[new_reachable as usize].swap(true, Relaxed)
                    })
            })
            .collect();
    }

    (0i32..=9_999)
        .filter(|&num| reachable_bitset[num as usize].load(Relaxed))
        .sum()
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

    #[test]
    fn octalify_matches_format() {
        for n in 0..=9_999u32 {
            assert_eq!(
                super::octalify(n),
                format!("{:o}", n).parse::<u32>().unwrap(),
            );
        }
    }
}
