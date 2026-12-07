#![allow(unused)]

use core::hint::black_box;

static __INPUT: &str = include_str!("../../cpp/day06/input.txt");

fn part1() -> u32 {
    let input: &str = black_box(__INPUT);

    let mut adjacency_list: Vec<Vec<u32>> = Vec::with_capacity(2_000);

    for _ in 0..2100 {
        adjacency_list.push(vec![]);
    }

    for line in input.lines() {
        //dbg!(line);
        let (first, tail) = line.split_once('-').unwrap();
        let first = first.parse::<u32>().unwrap();

        for other in tail.split(',') {
            let other = other.parse::<u32>().unwrap();
            adjacency_list[first as usize].push(other);
            adjacency_list[other as usize].push(first);
        }
    }

    //dbg!(&adjacency_list);

    let mut visited = vec![false; 2100];

    //dbg!(&adjacency_list);

    loop {
        let corners: Vec<u32> = adjacency_list
            .iter()
            .enumerate()
            .filter_map(|(i, adj)| {
                if visited[i] {
                    return None;
                }
                let neighbor_count = adj.iter().filter(|&&node| !visited[node as usize]).count();
                (neighbor_count == 1 || neighbor_count == 2).then_some(i as u32)
            })
            .collect();

        dbg!(&corners);

        if corners.len() == 4
            && adjacency_list[corners[0] as usize]
                .iter()
                .filter(|&&adj| !visited[adj as usize])
                .count()
                == 1
        {
            return dbg!(
                *adjacency_list[corners[0] as usize]
                    .iter()
                    .find(|&&adj| !visited[adj as usize])
                    .unwrap()
            );
        }

        for corner in corners {
            visited[corner as usize] = true;
        }
    }
}

fn part2() -> i32 {
    let input: &str = black_box(__INPUT);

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
