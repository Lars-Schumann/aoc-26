#![allow(unused)]
#![expect(clippy::just_underscores_and_digits)]

use core::hint::black_box;

use std::{
    collections::HashMap,
    fmt::{Display, Write},
};

static __INPUT: &[u8] = include_bytes!("../../cpp/day09/input.txt");

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Damaged,
    Obstructed,
    TraceVertical,
    TraceHorizontal,
    TraceBelowRight,
    TraceBelowLeft,
    TraceAboveRight,
    TraceAboveLeft,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Tile::Obstructed => b'#',
            Tile::Damaged => b'.',
            Tile::TraceVertical => b'|',
            Tile::TraceHorizontal => b'-',
            Tile::TraceBelowRight => b'F',
            Tile::TraceBelowLeft => b'7',
            Tile::TraceAboveRight => b'L',
            Tile::TraceAboveLeft => b'J',
        };
        f.write_char(c as char)
    }
}

// assume square grids
struct Grid {
    side_length: i32,
    buf: Vec<Tile>,
}

impl Grid {
    fn get(&self, (x, y): (i32, i32)) -> Option<Tile> {
        if !(0 <= x && x < self.side_length) {
            return None;
        }
        if !(0 <= y && y < self.side_length) {
            return None;
        }
        Some(self.buf[(x + y * self.side_length) as usize])
    }
    fn get_mut(&mut self, (x, y): (i32, i32)) -> Option<&mut Tile> {
        if !(0 <= x && x < self.side_length) {
            return None;
        }
        if !(0 <= y && y < self.side_length) {
            return None;
        }
        Some(&mut self.buf[(x + y * self.side_length) as usize])
    }
}

const DAMAGED: u8 = b'.';
const OBSTRUCTED: u8 = b'#';

fn part1() {
    let input: &[u8] = black_box(__INPUT);

    let grid_buf: Vec<Tile> = input
        .iter()
        .filter_map(|&b| match b {
            b'\n' => None,
            b'#' => Some(Tile::Obstructed),
            b'.' => Some(Tile::Damaged),
            b'|' => Some(Tile::TraceVertical),
            b'-' => Some(Tile::TraceHorizontal),
            b'F' => Some(Tile::TraceBelowRight),
            b'7' => Some(Tile::TraceBelowLeft),
            b'L' => Some(Tile::TraceAboveRight),
            b'J' => Some(Tile::TraceAboveLeft),
            _ => unreachable!(),
        })
        .collect();

    let mut grid = Grid {
        side_length: grid_buf.len().isqrt() as i32,
        buf: grid_buf,
    };

    let mut damaged: Vec<(i32, i32)> = vec![];

    for y in 0..grid.side_length {
        for x in 0..grid.side_length {
            let tile = grid.get((x, y)).unwrap();
            print!("{tile}");
            if tile == Tile::Damaged {
                damaged.push((x, y));
            }
        }
        println!();
    }

    // 1 2 3
    // 4 5 6
    // 7 8 9
    #[rustfmt::skip]
    loop {
        let mut i = 0;
        while i < damaged.len() {
            let (dmg_x, dmg_y) = damaged[i];
            let _1 = grid.get((dmg_x - 1, dmg_y - 1));
            let _2 = grid.get((dmg_x    , dmg_y - 1));
            let _3 = grid.get((dmg_x + 1, dmg_y - 1));

            let _4 = grid.get((dmg_x - 1, dmg_y    ));
            let _6 = grid.get((dmg_x + 1, dmg_y    ));

            let _7 = grid.get((dmg_x - 1, dmg_y + 1));
            let _8 = grid.get((dmg_x    , dmg_y + 1));
            let _9 = grid.get((dmg_x + 1, dmg_y + 1));

            if _2.is_none() && _4.is_none(){
                *grid.get_mut((dmg_x, dmg_y)).unwrap() = Tile::TraceBelowRight;
                damaged.swap_remove(i);
                continue;
            }
            if _2.is_none() && _6.is_none(){
                *grid.get_mut((dmg_x, dmg_y)).unwrap() = Tile::TraceBelowLeft;
                damaged.swap_remove(i);
                continue;
            }

            if _8.is_none() && _6.is_none(){
                *grid.get_mut((dmg_x, dmg_y)).unwrap() = Tile::TraceAboveLeft;
                damaged.swap_remove(i);
                continue;
            }

            if _8.is_none() && _4.is_none(){
                *grid.get_mut((dmg_x, dmg_y)).unwrap() = Tile::TraceAboveRight;
                damaged.swap_remove(i);
                continue;
            }
        }
    }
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
