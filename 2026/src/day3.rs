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

fn is_contained(grid: &Vec<Vec<char>>, pos: (i32, i32)) -> bool {
    pos.0 >= 0
        && pos.1 >= 0
        && pos.1 < grid.len() as i32
        && pos.0 < grid[pos.1 as usize].len() as i32
}

#[test]
fn part2() {
    let input = include_str!("../input/day3.txt");
    let full: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let mut positions = Vec::new();
    for (row_idx, row) in full.iter().enumerate() {
        for (col_idx, col) in row.iter().enumerate() {
            if *col == '#' {
                positions.push((col_idx as i32, row_idx as i32));
            }
        }
    }
    let mut res = 0;
    for i in 0..positions.len() {
        let a = positions[i];
        for j in i + 1..positions.len() {
            let b = positions[j];
            let x_diff = b.0 - a.0;
            let y_diff = b.1 - a.1;
            let c_pos = (a.0 - y_diff, a.1 + x_diff);
            let d_pos = (b.0 - y_diff, b.1 + x_diff);
            if is_contained(&full, c_pos)
                && is_contained(&full, d_pos)
                && full[c_pos.1 as usize][c_pos.0 as usize] == '#'
                && full[d_pos.1 as usize][d_pos.0 as usize] == '#'
            {
                res += 1;
            }
        }
    }
    assert_eq!(893, res / 2);
}
