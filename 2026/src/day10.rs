#![cfg(test)]

use std::collections::VecDeque;

#[derive(Debug)]
struct Grid {
    start_positions: Vec<(usize, usize)>,
    end_positions: Vec<(usize, usize)>,
    cells: Vec<Vec<char>>,
}

impl Grid {
    fn new(mut cells: Vec<Vec<char>>) -> Self {
        let mut start_positions = Vec::new();
        let mut end_positions = Vec::new();
        for (y, row) in cells.iter_mut().enumerate() {
            for (x, c) in row.iter_mut().enumerate() {
                if *c == '@' {
                    start_positions.push((x, y));
                    *c = '.';
                } else if *c == 'S' {
                    end_positions.push((x, y));
                    *c = '.';
                }
            }
        }
        Self {
            start_positions,
            end_positions,
            cells,
        }
    }

    fn width(&self) -> usize {
        self.cells[0].len()
    }

    fn height(&self) -> usize {
        self.cells.len()
    }

    fn find_dists(&self, pos: (usize, usize)) -> Vec<Vec<i32>> {
        let mut res = vec![vec![-1; self.width()]; self.height()];
        let mut queue = VecDeque::new();
        queue.push_back((pos, 0));
        while let Some(((x, y), dist)) = queue.pop_front() {
            if self.cells[y][x] == '.' && res[y][x] == -1 {
                res[y][x] = dist;
                queue.push_back(((x - 1, y), dist + 1));
                queue.push_back(((x + 1, y), dist + 1));
                queue.push_back(((x, y - 1), dist + 1));
                queue.push_back(((x, y + 1), dist + 1));
            }
        }
        res
    }

    fn find_fewest_instructions(&self) -> u64 {
        fn get_min(
            dists: &[Vec<Vec<i32>>],
            end_positions: &[(usize, usize)],
            selected: &mut [bool],
            idx: usize,
        ) -> u64 {
            if idx >= dists.len() {
                return 0;
            }
            let mut min = u64::MAX;
            for j in 0..end_positions.len() {
                let end = end_positions[j];
                let dist = dists[idx][end.1][end.0];
                if dist != -1 {
                    selected[j] = true;
                    min = min.min(dist as u64 + get_min(dists, end_positions, selected, idx + 1));
                    selected[j] = false;
                }
            }
            min
        }

        let dists: Vec<_> = self
            .start_positions
            .iter()
            .map(|p| self.find_dists(*p))
            .collect();
        get_min(
            &dists,
            &self.end_positions,
            &mut vec![false; self.end_positions.len()],
            0,
        )
    }
}

fn parse_input(input: &str) -> Vec<Grid> {
    let mut grids = Vec::new();

    let mut cells = Vec::new();
    for line in input.lines() {
        if line.is_empty() {
            grids.push(Grid::new(cells));
            cells = Vec::new();
        } else {
            cells.push(line.chars().collect());
        }
    }
    grids.push(Grid::new(cells));

    grids
}

#[test]
fn part1() {
    let input = include_str!("../input/day10.txt");
    let grids = parse_input(input);
    let res = grids
        .iter()
        .map(Grid::find_fewest_instructions)
        .product::<u64>();
    assert_eq!(32281804800, res);
}
