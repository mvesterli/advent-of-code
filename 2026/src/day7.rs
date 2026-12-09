#![cfg(test)]

use std::{
    collections::HashMap,
    ops::{AddAssign, DivAssign, Mul, MulAssign},
};

use regex::regex;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pos(f32, f32);

impl MulAssign<f32> for Pos {
    fn mul_assign(&mut self, rhs: f32) {
        self.0 *= rhs;
        self.1 *= rhs;
    }
}

impl DivAssign<f32> for Pos {
    fn div_assign(&mut self, rhs: f32) {
        self.0 /= rhs;
        self.1 /= rhs;
    }
}

impl AddAssign<Pos> for Pos {
    fn add_assign(&mut self, rhs: Pos) {
        self.0 += rhs.0;
        self.1 += rhs.1;
    }
}

impl Mul<f32> for Pos {
    type Output = Pos;

    fn mul(self, rhs: f32) -> Self::Output {
        Pos(self.0 * rhs, self.1 * rhs)
    }
}

#[derive(Clone, Debug)]
struct Variable {
    factor: f32,
    name: String,
}

impl Variable {
    fn new(name: String, factor: f32) -> Self {
        Self { name, factor }
    }
}

impl From<String> for Variable {
    fn from(name: String) -> Self {
        Self { factor: 1.0, name }
    }
}

#[derive(Clone, Debug)]
struct Expression {
    variables: Vec<Variable>,
    constant: Pos,
}

impl Expression {
    fn constant(lhs: String, value: Pos) -> Self {
        Self {
            variables: vec![Variable::new(lhs, -1.0)],
            constant: value,
        }
    }

    fn relative(lhs: String, value: Pos, other: String) -> Self {
        Self {
            variables: vec![Variable::new(lhs, -1.0), Variable::from(other)],
            constant: value,
        }
    }

    fn between(lhs: String, a: String, b: String) -> Self {
        Self {
            variables: vec![
                Variable::new(lhs, -1.0),
                Variable::new(a, 0.5),
                Variable::new(b, 0.5),
            ],
            constant: Pos(0.0, 0.0),
        }
    }

    fn isolate(&self, var: &str) -> Expression {
        let var = self
            .variables
            .iter()
            .find(|v| v.name == var)
            .expect("should contain variable");

        let mut res = self.clone();
        res.variables.retain(|v| v.name != var.name);
        for v in &mut res.variables {
            v.factor /= -var.factor;
        }
        res.constant /= -var.factor;
        res
    }

    fn reduce(&mut self, solved: &HashMap<String, Pos>) {
        for var in &mut self.variables {
            if solved.contains_key(&var.name) {
                self.constant += solved[&var.name] * var.factor;
                var.factor = 0.0;
            }
        }
        self.variables.retain(|v| v.factor != 0.0);
    }

    fn substitute(&mut self, var: &str, expr: &Expression) {
        let Some(var) = self.variables.iter().find(|v| v.name == var).cloned() else {
            return;
        };
        self.variables.retain(|v| v.name != var.name);

        for v in &expr.variables {
            if let Some(existing) = self.variables.iter_mut().find(|v2| v2.name == v.name) {
                existing.factor += var.factor * v.factor;
            } else {
                self.variables
                    .push(Variable::new(v.name.clone(), var.factor * v.factor));
            }
        }
        self.constant += expr.constant * var.factor;
    }
}

fn parse_input(text: &str) -> Vec<Expression> {
    let re = regex!(
        r"(\w+) is ((at (\d+),(\d+))|(([+-]\d+),([+-]\d+) from (\w+))|(between (\w+) and (\w+)))"
    );
    let mut equations = Vec::new();

    for line in text.lines() {
        let captures = re.captures(line).unwrap();
        let id = captures.get(1).unwrap().as_str().to_owned();
        if captures.get(3).is_some() {
            let x = captures.get(4).unwrap().as_str().parse().unwrap();
            let y = captures.get(5).unwrap().as_str().parse().unwrap();
            equations.push(Expression::constant(id, Pos(x, y)));
        } else if captures.get(6).is_some() {
            let dx = captures.get(7).unwrap().as_str().parse().unwrap();
            let dy = captures.get(8).unwrap().as_str().parse().unwrap();
            let other = captures.get(9).unwrap().as_str().to_owned();
            equations.push(Expression::relative(id, Pos(dx, dy), other));
        } else if captures.get(10).is_some() {
            let a = captures.get(11).unwrap().as_str().to_owned();
            let b = captures.get(12).unwrap().as_str().to_owned();
            equations.push(Expression::between(id, a, b));
        } else {
            panic!()
        };
    }
    equations
}

fn solve(mut equations: Vec<Expression>, target: &str) -> Pos {
    let mut solved = HashMap::new();
    let mut substitutions = Vec::new();
    while !solved.contains_key(target) {
        let mut progress = true;
        while progress {
            progress = false;
            for eq in &mut equations {
                eq.reduce(&solved);
            }
            equations.retain(|v| v.variables.len() > 0);
            for eq in &equations {
                if eq.variables.len() == 1 {
                    let var = &eq.variables[0].name;
                    solved.insert(var.clone(), eq.isolate(var).constant);
                    progress = true;
                }
            }
        }

        if equations.is_empty() {
            substitutions.reverse();
            std::mem::swap(&mut equations, &mut substitutions);
            continue;
        }
        let first_eq = equations.first().unwrap().clone();
        let first_var = first_eq.variables.first().unwrap().clone();
        substitutions.push(first_eq.clone());
        let substitution = first_eq.isolate(&first_var.name);
        for eq in &mut equations {
            eq.substitute(&first_var.name, &substitution);
        }
    }
    *solved.get(target).unwrap()
}

#[test]
fn part1() {
    let input = include_str!("../input/day7.txt");
    let equations = parse_input(input);
    let pos = solve(equations, "SHOVEL");
    assert_eq!(Pos(17123.0, 16607.0), pos);
}

#[test]
fn part2() {
    let input = include_str!("../input/day7.txt");
    let equations = parse_input(input);
    let pos = solve(equations, "X");
    assert_eq!(Pos(15118.0, 10591.0), pos);
}
