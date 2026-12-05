#![cfg(test)]

use regex::regex;

#[derive(Debug)]
enum Operation {
    Input(usize),
    Mul(usize),
    Div(usize),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Operation {
    fn parse(s: &str) -> Self {
        let re = regex!(r"\[([*/])?(\d)(?:->(\d))?|(oct|bksp)\]");
        let captures = re.captures(s).unwrap();
        let op = captures.get(1).map(|v| v.as_str());
        let num = captures
            .get(2)
            .map(|v| v.as_str().parse::<usize>().unwrap());
        let replace = captures.get(3).map(|v| v.as_str().to_owned());
        let special = captures.get(4).map(|v| v.as_str());
        if special == Some("oct") {
            Self::Oct
        } else if special == Some("bksp") {
            Self::Bksp
        } else if let Some(num) = num {
            if let Some(replace) = replace {
                Self::Replace(num.to_string(), replace)
            } else if op == Some("*") {
                Self::Mul(num)
            } else if op == Some("/") {
                Self::Div(num)
            } else {
                Self::Input(num)
            }
        } else {
            panic!()
        }
    }

    fn exec(&self, num: usize) -> usize {
        match self {
            Operation::Input(v) => num * 10 + v,
            Operation::Mul(v) => num * v,
            Operation::Div(v) => num / v,
            Operation::Replace(a, b) => num.to_string().replace(a, b).parse().unwrap(),
            Operation::Oct => format!("{:o}", num).parse().unwrap(),
            Operation::Bksp => num / 10,
        }
    }
}

fn solve1(reachable: &mut [bool], ops: &[Operation], num: usize, depth: i32) {
    if depth == 4 {
        return;
    }

    reachable[num] = true;
    for op in ops {
        solve1(reachable, ops, op.exec(num), depth + 1);
    }
}

#[test]
fn part1() {
    let input = include_str!("../input/day5.txt");
    let ops: Vec<_> = input
        .split_ascii_whitespace()
        .map(Operation::parse)
        .collect();

    let mut reachable = vec![false; 1000];
    solve1(&mut reachable, &ops, 0, 0);
    let res = reachable
        .iter()
        .enumerate()
        .map(|(idx, v)| if *v { idx } else { 0 })
        .sum::<usize>();
    assert_eq!(17816, res);
}

fn solve2(reachable: &mut [bool], ops: &[Operation], num: usize) {
    if num >= 10000 || reachable[num] {
        return;
    }

    reachable[num] = true;
    for op in ops {
        solve2(reachable, ops, op.exec(num));
    }
}

#[test]
fn part2() {
    let input = include_str!("../input/day5.txt");
    let ops: Vec<_> = input
        .split_ascii_whitespace()
        .map(Operation::parse)
        .collect();

    let mut reachable = vec![false; 10000];
    solve2(&mut reachable, &ops, 0);
    let res = reachable
        .iter()
        .enumerate()
        .map(|(idx, v)| if *v { idx } else { 0 })
        .sum::<usize>();
    assert_eq!(39998223, res);
}
