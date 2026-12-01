#![cfg(test)]

use std::collections::HashMap;

#[test]
fn part1() {
    let input = include_str!("../input/day1.txt");
    let input: Vec<_> = input
        .split_ascii_whitespace()
        .map(|v| v.parse::<i32>().unwrap())
        .collect();
    let mut counts = HashMap::<i32, u64>::new();
    for v in input {
        *counts.entry(v).or_insert(0) += 1
    }

    let mut ordered: Vec<_> = counts.iter().collect();
    ordered.sort_by(|a, b| a.1.cmp(b.1).reverse());
    let result = ordered[0].0 * ordered[1].0 * ordered[2].0;
    assert_eq!(33712536, result);
}

#[test]
fn part2() {
    let input = include_str!("../input/day1.txt");
    let input: Vec<_> = input
        .split_ascii_whitespace()
        .map(|v| v.parse::<i32>().unwrap())
        .collect();
    let mut counts = HashMap::<i32, u64>::new();
    for v in input {
        *counts.entry(v).or_insert(0) += 1
    }

    let mut ordered: Vec<_> = counts.iter().collect();
    ordered.sort_by(|a, b| a.1.cmp(b.1));
    let result = ordered[0].0 * ordered[1].0 * ordered[2].0;
    assert_eq!(39373224, result);
}
