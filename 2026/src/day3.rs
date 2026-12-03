#![cfg(test)]

use itertools::Itertools;

#[test]
fn part1() {
    let input = include_str!("../input/day3.txt");
    let full: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let mut sparse = Vec::new();
    for (line_idx, line) in input.lines().enumerate() {
        sparse.push(Vec::new());
        for (idx, c) in line.chars().enumerate() {
            if c == '#' {
                sparse[line_idx].push(idx);
            }
        }
    }
    let mut res = 0;
    for line_idx in 0..sparse.len() {
        for pair in sparse[line_idx].iter().array_combinations::<2>() {
            let diff = pair[1] - pair[0];
            if line_idx + diff < sparse.len()
                && full[line_idx + diff][*pair[0]] == '#'
                && full[line_idx + diff][*pair[1]] == '#'
            {
                res += 1;
            }
        }
    }
    assert_eq!(267, res);
}
