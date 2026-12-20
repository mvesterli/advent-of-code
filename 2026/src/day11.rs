#![cfg(test)]

use regex::regex;

// Inclusive
#[derive(Clone, Copy, Debug, PartialOrd, Ord, PartialEq, Eq)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn sub(&self, v: i64) -> Self {
        Self {
            start: self.start - v,
            end: self.end - v,
        }
    }

    fn negate(&self) -> Self {
        Self {
            start: -self.end,
            end: -self.start,
        }
    }

    fn union(&mut self, r: Range) -> Option<Range> {
        if r.start <= self.end + 1 {
            self.end = self.end.max(r.end);
            None
        } else {
            Some(r)
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Comparision {
    Less,
    Greater,
}

#[derive(Debug, Clone, Copy)]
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

    fn limit(&self, range: Range) -> Option<Range> {
        match self.comp {
            Comparision::Less => {
                if self.value <= range.start {
                    None
                } else {
                    Some(Range {
                        start: range.start,
                        end: range.end.min(self.value - 1),
                    })
                }
            }
            Comparision::Greater => {
                if self.value >= range.end {
                    None
                } else {
                    Some(Range {
                        start: range.start.max(self.value + 1),
                        end: range.end,
                    })
                }
            }
        }
    }

    fn reverse(&self) -> Self {
        match self.comp {
            Comparision::Less => Self {
                comp: Comparision::Greater,
                value: self.value - 1,
            },
            Comparision::Greater => Self {
                comp: Comparision::Less,
                value: self.value + 1,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Expression {
    Add(i64),
    Sub(i64),
}

#[derive(Clone, Copy, Debug)]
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

    fn get_inputs(&self, range: Range) -> Vec<Range> {
        let new_range = match self.expr {
            Expression::Add(v) => range.sub(v),
            Expression::Sub(v) => range.sub(v).negate(),
        };
        let mut inputs = Vec::new();
        if let Some(cond) = self.condition {
            if let Some(r) = cond.limit(new_range) {
                inputs.push(r);
            }
            if let Some(r) = cond.reverse().limit(range) {
                inputs.push(r);
            }
        } else {
            inputs.push(new_range);
        }
        inputs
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

#[test]
fn part2() {
    let input = include_str!("../input/day11.txt");
    let operations: Vec<_> = input.lines().map(Operation::parse).collect();
    let mut ranges = vec![Range {
        start: 2026,
        end: 2026,
    }];
    for op in operations.iter().rev() {
        let mut new_ranges: Vec<_> = ranges.iter().flat_map(|r| op.get_inputs(*r)).collect();
        new_ranges.sort();

        ranges.clear();
        ranges.push(new_ranges[0]);
        for r in &new_ranges[1..] {
            if let Some(r) = ranges.last_mut().unwrap().union(*r) {
                ranges.push(r);
            }
        }
    }
    let res: i64 = ranges.iter().map(|r| r.end - r.start + 1).sum();
    assert_eq!(195379483428990, res);
}
