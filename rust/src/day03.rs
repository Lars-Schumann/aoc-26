#![allow(unused)]

use std::sync::atomic::AtomicU32;

use rayon::prelude::*;

static INPUT: &[u8; 20022] = include_bytes!("../../cpp/day03/input.txt");

const TREE: u8 = b'#';

fn part1() -> u32 {
    let input: &[u8; 20022] = core::hint::black_box(INPUT);
    assert_eq!(input.len(), 142 * 141);
    let grid: &[[u8; 142]; 141] = unsafe { core::mem::transmute(input) };

    let mut count: AtomicU32 = AtomicU32::new(0);

    (0..141).into_par_iter().for_each(|x| {
        for y in 0..141 {
            for square_len in 1..141 - x.max(y) {
                if grid[x][y] == TREE
                    && grid[x + square_len][y] == TREE
                    && grid[x][y + square_len] == TREE
                    && grid[x + square_len][y + square_len] == TREE
                {
                    count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
        }
    });

    count.into_inner()
}

fn part2() -> u32 {
    let input: &[u8; 20022] = core::hint::black_box(INPUT);
    assert_eq!(input.len(), 142 * 141);
    let grid: &[[u8; 142]; 141] = unsafe { core::mem::transmute(input) };

    let mut count: AtomicU32 = AtomicU32::new(0);

    (0..141).into_par_iter().for_each(|x| {
        for y in 0..141 {
            for square_len in 1..141 - x.max(y) {
                for rotation in 0..square_len {
                    if grid[x + rotation][y] == TREE
                        && grid[x + square_len - rotation][y + square_len] == TREE
                        && grid[x][y + square_len - rotation] == TREE
                        && grid[x + square_len][y + rotation] == TREE
                    {
                        count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                }
            }
        }
    });

    count.into_inner()
}

#[cfg(test)]
mod tests {
    use test::Bencher;

    #[test]
    fn par1() {
        dbg!(super::part1());
    }

    #[test]
    fn part2() {
        dbg!(super::part2());
    }

    #[bench]
    fn bench_part1(b: &mut Bencher) {
        b.iter(super::part1);
    }

    #[bench]
    fn bench_part2(b: &mut Bencher) {
        b.iter(super::part2);
    }
}
