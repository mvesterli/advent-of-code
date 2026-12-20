#![cfg(test)]

use regex::regex;

#[derive(Debug)]
enum Comparision {
    Less,
    Greater,
}

#[derive(Debug)]
struct Condition {
    comp: Comparision,
    value: i64,
}

impl Condition {
    fn evaluate(&self, value: i64) -> bool {
        match self.comp {
            Comparision::Less => value < self.value,
            Comparision::Greater => value > self.value,
        }
    }
}

#[derive(Debug)]
enum Expression {
    Add(i64),
    Sub(i64),
}

#[derive(Debug)]
struct Operation {
    condition: Option<Condition>,
    expr: Expression,
}

impl Operation {
    fn parse(line: &str) -> Self {
        let re = regex!(r"acc = (acc|-?\d+) [+-] (acc|-?\d+)( if acc ([<>]) (-?\d+))?");
        let captures = re.captures(line).unwrap();
        let condition = captures.get(4).and_then(|op| {
            captures.get(5).map(|v| Condition {
                comp: if op.as_str() == "<" {
                    Comparision::Less
                } else {
                    Comparision::Greater
                },
                value: v.as_str().parse().unwrap(),
            })
        });
        let expr = if captures.get(1).unwrap().as_str() == "acc" {
            Expression::Add(
                captures
                    .get(2)
                    .and_then(|s| s.as_str().parse().ok())
                    .unwrap(),
            )
        } else {
            Expression::Sub(
                captures
                    .get(1)
                    .and_then(|s| s.as_str().parse().ok())
                    .unwrap(),
            )
        };
        Operation { condition, expr }
    }

    fn apply(&self, value: i64) -> i64 {
        if let Some(cond) = &self.condition
            && !cond.evaluate(value)
        {
            value
        } else {
            match self.expr {
                Expression::Add(v) => value + v,
                Expression::Sub(v) => v - value,
            }
        }
    }
}

#[test]
fn part1() {
    let input = include_str!("../input/day11.txt");
    let operations: Vec<_> = input.lines().map(Operation::parse).collect();
    let mut state = 2026;
    for op in operations {
        state = op.apply(state);
    }
    assert_eq!(11308179, state);
}
