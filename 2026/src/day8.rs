#![cfg(test)]

#[derive(Clone, Copy, Debug)]
struct Range {
    start: usize,
    len: usize,
    reverse: bool,
}

impl Range {
    fn new(start: usize, len: usize) -> Self {
        Self {
            start: start - 1,
            len,
            reverse: false,
        }
    }

    fn end(&self) -> usize {
        self.start + self.len
    }
}

fn solve(seed: &str, range: Range) -> Vec<char> {
    let mut seed: Vec<char> = seed.chars().collect();
    let mut i = 1;
    while seed.len() < range.end() {
        let mut extended = seed[i - 1..i + i - 1].to_vec();
        extended.reverse();
        seed.extend_from_slice(&extended);
        i += 1;
    }
    let mut res: Vec<char> = seed[range.start..range.end()].iter().copied().collect();
    if range.reverse {
        res.reverse();
    }
    res
}

#[test]
fn part1() {
    let seed = "jshtfdmc";
    let range = Range::new(1345, 16);
    let res: String = solve(seed, range).iter().collect();
    assert_eq!("jcmdfshfthmdftjc", res);
}

fn reduce(seed_len: usize, range: Range) -> Option<Range> {
    let mut idx = 1;
    let mut longer_start = seed_len;
    let mut longer_end = seed_len + 1;
    while longer_end < range.end() {
        idx += 1;
        longer_start = longer_end;
        longer_end += idx;
    }
    if longer_start > range.start {
        None
    } else {
        let shorter_end = idx - 1 + idx;
        Some(Range {
            start: shorter_end - (range.start - longer_start) - range.len,
            len: range.len,
            reverse: !range.reverse,
        })
    }
}

#[test]
fn part2() {
    let seed = "jshtfdmc";
    let mut range = Range::new(1345 + 100_000_000_000_000, 16);
    while let Some(short) = reduce(seed.len(), range) {
        range = short;
    }
    let res: String = solve(seed, range).iter().collect();
    assert_eq!("htfshjcfdfshjcmd", res);
}
