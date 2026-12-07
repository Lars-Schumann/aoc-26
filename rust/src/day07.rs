#![allow(unused)]

use core::hint::black_box;

use std::collections::HashMap;

static __INPUT: &str = include_str!("../../cpp/day07/input.txt");

fn part1() -> (i32, i32) {
    #[derive(Debug)]
    enum Unknown {
        Delta { x: i32, y: i32, from: String },
        Between(String, String),
    }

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
    use z3::ast::Real;

    enum Fact {
        Exact { x: i64, y: i64 },
        Between { first: String, second: String },
        Delta { x: i64, y: i64, from: String },
    }
    let input: &str = black_box(__INPUT);

    let mut knowledge: Vec<(String, Fact)> = vec![];

    for line in input.lines() {
        let mut parts = line.split_ascii_whitespace();

        let name = parts.next().unwrap().to_owned();
        parts.next(); // "is"

        match parts.next().unwrap() {
            "at" => {
                let (x, y) = parts.next().unwrap().split_once(',').unwrap();
                let (x, y) = (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap());
                knowledge.push((name, Fact::Exact { x, y }));
            }
            "between" => {
                let a = parts.next().unwrap().to_owned();
                parts.next(); // "and"
                let b = parts.next().unwrap().to_owned();
                knowledge.push((
                    name,
                    Fact::Between {
                        first: a,
                        second: b,
                    },
                ));
            }
            delta => {
                let (x, y) = delta.split_once(',').unwrap();
                let (x, y) = (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap());

                parts.next(); // "from"
                let other_name = parts.next().unwrap().to_owned();

                knowledge.push((
                    name,
                    Fact::Delta {
                        x,
                        y,
                        from: other_name,
                    },
                ));
            }
        }
    }

    dbg!(knowledge.len());

    let solver = z3::Solver::new();

    for (name, fact) in knowledge {
        let name_x = Real::new_const(format!("{name}__x"));
        let name_y = Real::new_const(format!("{name}__y"));

        match fact {
            Fact::Exact { x, y } => {
                solver.assert(name_x.eq(Real::from_rational(x, 1)));
                solver.assert(name_y.eq(Real::from_rational(y, 1)));
            }
            Fact::Between { first, second } => {
                let first_x = Real::new_const(format!("{first}__x"));
                let first_y = Real::new_const(format!("{first}__y"));

                let second_x = Real::new_const(format!("{second}__x"));
                let second_y = Real::new_const(format!("{second}__y"));

                solver.assert((first_x + second_x).eq(&name_x + &name_x));
                solver.assert((first_y + second_y).eq(&name_y + &name_y));
            }
            Fact::Delta { x, y, from } => {
                let from_x = Real::new_const(format!("{from}__x"));
                let from_y = Real::new_const(format!("{from}__y"));

                solver.assert((from_x + Real::from_rational(x, 1)).eq(name_x));
                solver.assert((from_y + Real::from_rational(y, 1)).eq(name_y));
            }
        }
    }

    let sln_x = Real::new_const("X__x");
    let sln_y = Real::new_const("X__y");

    for [x, y] in solver.solutions([sln_x, sln_y], false) {
        println!("({x:#}, {y:#})");
    }

    0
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
