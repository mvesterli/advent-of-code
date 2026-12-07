#![cfg(test)]

use itertools::Itertools;

fn parse_edges(input: &str) -> Vec<(usize, usize)> {
    input
        .lines()
        .flat_map(|line| {
            let parts: [&str; 2] = line.split('-').collect_array().unwrap();
            let id: usize = parts[0].parse().unwrap();
            parts[1]
                .split(',')
                .map(move |v| (id, v.parse::<usize>().unwrap()))
        })
        .collect()
}

fn create_adj_list(edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let max_id = edges.iter().map(|e| e.0.max(e.1)).max().unwrap();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); max_id + 1];
    for edge in edges {
        adj[edge.0].push(edge.1);
        adj[edge.1].push(edge.0);
    }
    adj
}

fn create_grid(adj_list: &[Vec<usize>]) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
    let width = adj_list.iter().filter(|v| v.len() == 3).count() / 4 + 2;
    let mut grid = vec![None; width * width];
    let mut placements = vec![None; adj_list.len()];

    let corner = (0..adj_list.len())
        .find(|i| adj_list[*i].len() == 2)
        .unwrap();
    let mut next = corner;
    for col in 0..width {
        grid[col] = Some(next);
        placements[next] = Some(col);
        next = *adj_list[next]
            .iter()
            .find(|v| adj_list[**v].len() < 4 && placements[**v].is_none())
            .expect("should find next top row value");
    }
    for row in 1..width {
        for col in 0..width {
            let idx = row * width + col;
            let above = grid[idx - width].unwrap();
            let id = *adj_list[above]
                .iter()
                .find(|v| placements[**v].is_none())
                .expect("Could not find below id");
            grid[idx] = Some(id);
            placements[id] = Some(idx);
        }
    }
    (grid, placements)
}

#[test]
fn part1() {
    let input = include_str!("../input/day6.txt");
    let edges = parse_edges(input);
    let adj_list = create_adj_list(&edges);
    let (grid, _) = create_grid(&adj_list);
    let width = grid.len().isqrt();
    let res = grid[width / 2 * width + width / 2].expect("Center should have value");
    assert_eq!(1657, res);
}

#[test]
fn part2() {
    let input = include_str!("../input/day6.txt");
    let edges = parse_edges(input);
    let adj_list = create_adj_list(&edges);
    let (grid, placements) = create_grid(&adj_list);
    let width = grid.len().isqrt();
    let p1 = to_pos(placements[1].unwrap(), width);
    let p2 = to_pos(placements[2].unwrap(), width);
    let p3 = to_pos(placements[3].unwrap(), width);
    let target = to_pos(placements[2026].unwrap(), width);

    let c1 = Vec2(47.0, 30.0);
    let c2 = Vec2(29.0, 59.0);
    let c3 = Vec2(56.0, 35.0);

    let v1 = p2.sub(p1);
    let v2 = p3.sub(p1);
    let to_target = target.sub(p1);
    let det = v1.cross(v2);
    let u = -to_target.cross(v1) / det;
    let v = to_target.cross(v2) / det;

    let res = c1.add(c2.sub(c1).scale(v)).add(c3.sub(c1).scale(u));
    assert_eq!(30, res.0.round() as i32);
    assert_eq!(40, res.1.round() as i32);
}

fn to_pos(placement: usize, width: usize) -> Vec2 {
    Vec2((placement % width) as f32, (placement / width) as f32)
}

#[derive(Clone, Copy, Debug)]
struct Vec2(f32, f32);

impl Vec2 {
    fn cross(&self, o: Self) -> f32 {
        self.0 * o.1 - self.1 * o.0
    }

    fn add(&self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1)
    }

    fn sub(&self, o: Self) -> Self {
        Self(self.0 - o.0, self.1 - o.1)
    }

    fn scale(&self, f: f32) -> Self {
        Self(self.0 * f, self.1 * f)
    }
}
