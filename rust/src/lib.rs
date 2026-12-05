#![cfg_attr(test, feature(test))]
#![feature(const_array, const_trait_impl)]
#[cfg(test)]
extern crate test;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

mod day03;
mod day04;
mod day05;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
