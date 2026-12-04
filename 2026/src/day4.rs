#![cfg(test)]

fn matches(code: &str, len: usize) -> bool {
    let mut assignments = vec!['?'; len];
    for (idx, c) in code.chars().enumerate() {
        if c == '?' || assignments[idx % len] == c {
            continue;
        }
        if assignments[idx % len] != '?' {
            return false;
        }
        assignments[idx % len] = c;
    }
    true
}

fn find_min_len(code: &str) -> usize {
    for i in 1..code.len() {
        if matches(code, i) {
            return i;
        }
    }
    code.len()
}

#[test]
fn part1() {
    let input = include_str!("../input/day4.txt");
    let res: usize = input.lines().map(find_min_len).sum();
    assert_eq!(7984, res);
}

#[test]
fn part2() {
    let input: String = include_str!("../input/day4.txt")
        .lines()
        .flat_map(|v| v.chars())
        .collect();
    let res = find_min_len(&input);
    assert_eq!(1999, res);
}
