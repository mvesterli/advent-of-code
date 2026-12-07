#![cfg(test)]

use std::collections::HashMap;

use regex::regex;

#[derive(Debug)]
enum Expr {
    Absolute(i32, i32),
    Relative(i32, i32, String),
    Between(String, String),
}

fn parse_input(input: &str) -> HashMap<String, Expr> {
    let re = regex!(
        r"(\w+) is ((at (\d+),(\d+))|(([+-]\d+),([+-]\d+) from (\w+))|(between (\w+) and (\w+)))"
    );
    let mut dict = HashMap::new();
    for line in input.lines() {
        let captures = re.captures(line).unwrap();
        let pos = if captures.get(3).is_some() {
            Expr::Absolute(
                captures.get(4).unwrap().as_str().parse().unwrap(),
                captures.get(5).unwrap().as_str().parse().unwrap(),
            )
        } else if captures.get(6).is_some() {
            Expr::Relative(
                captures.get(7).unwrap().as_str().parse().unwrap(),
                captures.get(8).unwrap().as_str().parse().unwrap(),
                captures.get(9).unwrap().as_str().to_owned(),
            )
        } else if captures.get(10).is_some() {
            Expr::Between(
                captures.get(11).unwrap().as_str().to_owned(),
                captures.get(12).unwrap().as_str().to_owned(),
            )
        } else {
            panic!()
        };
        dict.insert(captures.get(1).unwrap().as_str().to_owned(), pos);
    }
    dict
}

fn solve(map: &HashMap<String, Expr>, name: &str) -> (i32, i32) {
    match map.get(name).unwrap() {
        Expr::Absolute(x, y) => (*x, *y),
        Expr::Relative(dx, dy, name) => {
            let (x, y) = solve(map, name);
            (x + dx, y + dy)
        }
        Expr::Between(a, b) => {
            let a = solve(map, a);
            let b = solve(map, b);
            ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
        }
    }
}

#[test]
fn part1() {
    let input = include_str!("../input/day7.txt");
    let dict = parse_input(input);
    let res = solve(&dict, "SHOVEL");
    assert_eq!((17123, 16607), res);
}
