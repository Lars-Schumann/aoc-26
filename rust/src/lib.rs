#![feature(test)]
#![feature(ascii_char)]
#![feature(stmt_expr_attributes)]

#[cfg(test)]
extern crate test;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day11;
