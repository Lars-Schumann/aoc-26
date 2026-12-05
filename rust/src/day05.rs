#![allow(unused)]

use core::hint::black_box;
use rayon::prelude::*;

use crate::day05::Button::Append;

static __INPUT: &[u8] = include_bytes!("../../cpp/day05/input.txt");

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { from: i32, to: i32 },
    Oct,
    Bksp,
}

fn apply_button_press_p1(button: Button, display: i32) -> i32 {
    let mut display_string = display.to_string();

    match button {
        Append(num) => {
            if display == 0 {
                num
            } else {
                display_string.push_str(&num.to_string());
                display_string.parse().unwrap()
            }
        }
        Button::Multiply(num) => display * num,
        Button::Divide(num) => display / num,
        Button::Replace { from, to } => display_string
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Button::Oct => format!("{:o}", display).parse().unwrap(),
        Button::Bksp => display / 10,
    }
}

fn apply_button_press_p2(button: Button, display: i32) -> i32 {
    let new_display = apply_button_press_p1(button, display);

    if new_display <= 9999 {
        new_display
    } else {
        display
    }
}

fn parse_input(input: &[u8]) -> Vec<Button> {
    input
        .split(|&b| b == b' ')
        .map(|button| &button[1..button.len() - 1])
        .map(|button| {
            // dbg!(button.as_ascii().unwrap());
            match button[0] {
                b'o' => Button::Oct,
                b'b' => Button::Bksp,
                b'*' => Button::Multiply((button[1] - b'0') as i32),
                b'/' => Button::Divide((button[1] - b'0') as i32),
                num @ b'0'..=b'9' if button.len() == 1 => Append((num - b'0') as i32),
                num => {
                    // assert!(button[1] == b'-' && button[2] == b'>');
                    Button::Replace {
                        from: (num - b'0') as i32,
                        to: (button[3] - b'0') as i32,
                    }
                }
            }
        })
        .collect()
}

fn part1() -> i32 {
    let input: &[u8] = black_box(__INPUT);

    let buttons: Vec<Button> = parse_input(input);
    let buttons_no_bksp: Vec<Button> = buttons
        .clone()
        .into_iter()
        .filter(|&b| b != Button::Bksp)
        .collect();
    //dbg!(buttons);

    let mut reachable: Vec<i32> = Vec::with_capacity(10_000);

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

    let mut reachable_displays: Vec<i32> = vec![0];

    let mut reachable_bitset: [bool; 10_000] = [false; _];
    reachable_bitset[0] = true;

    let mut newly_reached_nums: Vec<i32> = vec![0];

    loop {
        let mut bitset_has_changed = false;
        let mut new_newly_reached_nums: Vec<i32> = vec![];

        for &num in &newly_reached_nums {
            if reachable_bitset[num as usize] {
                for &button in &buttons {
                    let new_reachable = apply_button_press_p2(button, num);
                    if reachable_bitset[new_reachable as usize] {
                        continue;
                    } else {
                        bitset_has_changed = true;
                        new_newly_reached_nums.push(new_reachable);
                        reachable_bitset[new_reachable as usize] = true;
                    }
                }
            }
        }
        if !bitset_has_changed {
            break;
        }
        newly_reached_nums = new_newly_reached_nums;
    }

    (0i32..=9_999)
        .filter(|&num| reachable_bitset[num as usize])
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
}
