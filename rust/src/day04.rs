#![allow(unused)]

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
    let barcode: Vec<u8> = core::hint::black_box(__INPUT)
        .iter()
        .copied()
        .filter(|&b| b != b'\n')
        .collect();

    (1..=barcode.len())
        .find(|&stride_length| stride_works(&barcode, stride_length))
        .expect("any stride length >=`input.len()` should always work")
}

#[cfg(test)]
mod test {
    use test::Bencher;

    #[test]
    fn part2() {
        dbg!(super::part2());
    }

    #[bench]
    fn bench_part2(b: &mut Bencher) {
        b.iter(super::part2);
    }
}
