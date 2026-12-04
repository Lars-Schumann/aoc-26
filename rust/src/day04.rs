#![allow(unused)]

use core::hint::black_box;
use rayon::prelude::*;

static __INPUT: &[u8] = include_bytes!("../../cpp/day04/input.txt");

fn stride_works(input: &[u8], stride_length: usize) -> bool {
    (0..stride_length).all(|offset| {
        let mut colors = input
            .iter()
            .skip(offset)
            .step_by(stride_length)
            .filter(|&&b| b != b'?');
        match colors.next() {
            Some(first) => colors.all(|b| b == first),
            None => true,
        }
    })
}

fn part2() -> usize {
    let barcode: Vec<u8> = black_box(__INPUT)
        .iter()
        .copied()
        .filter(|&b| b != b'\n')
        .collect();

    (1..=barcode.len())
        .find(|&stride_length| stride_works(&barcode, stride_length))
        .expect("any stride length >= input.len() should always work")
}

fn part1() -> usize {
    let barcodes: &[u8] = black_box(__INPUT);

    barcodes
        .par_split(|&b| b == b'\n')
        .map(|barcode| {
            (1..=barcode.len())
                .find(|&stride_length| stride_works(barcode, stride_length))
                .expect("this needs to work")
        })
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
