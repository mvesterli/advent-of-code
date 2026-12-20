#![cfg(test)]

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
};

#[derive(Debug)]
struct Grid {
    start_positions: Vec<(usize, usize)>,
    end_positions: Vec<(usize, usize)>,
    cells: Vec<Vec<char>>,
}

impl Grid {
    fn new(cells: Vec<Vec<char>>) -> Self {
        let mut start_positions = Vec::new();
        let mut end_positions = Vec::new();
        for (y, row) in cells.iter().enumerate() {
            for (x, c) in row.iter().enumerate() {
                if *c == '@' {
                    start_positions.push((x, y));
                } else if *c == 'S' {
                    end_positions.push((x, y));
                }
            }
        }
        Self {
            start_positions,
            end_positions,
            cells,
        }
    }

    fn parse_input(input: &str) -> Vec<Self> {
        let mut grids = Vec::new();

        let mut cells = Vec::new();
        for line in input.lines() {
            if line.is_empty() {
                grids.push(Self::new(cells));
                cells = Vec::new();
            } else {
                cells.push(line.chars().collect());
            }
        }
        grids.push(Self::new(cells));

        grids
    }

    fn width(&self) -> usize {
        self.cells[0].len()
    }

    fn height(&self) -> usize {
        self.cells.len()
    }
}

#[derive(Clone, Copy, Debug)]
struct BitRange {
    start: u32,
    end: u32,
}

impl BitRange {
    fn extract(&self, value: usize) -> usize {
        (value & ((1 << self.end) - 1)) >> self.start
    }
}

struct PreprocessedGrid {
    grid: Grid,
    ids: Vec<Vec<Option<(usize, usize)>>>,
    dists_to_end: Vec<Vec<u64>>,
    adj_list: Vec<Vec<[usize; 4]>>,
    bit_ranges: Vec<BitRange>,
}

impl PreprocessedGrid {
    pub fn new(grid: Grid) -> Self {
        let mut ids = vec![vec![None; grid.width()]; grid.height()];
        let mut dists_to_end = Vec::new();
        let mut bit_ranges = Vec::new();

        let mut start_bit = 0;
        let mut queue = VecDeque::new();
        for (sub_idx, end_pos) in grid.end_positions.iter().enumerate() {
            let mut sub_dists_to_end = Vec::new();

            queue.push_back((*end_pos, 0));
            let mut next_id: usize = 0;
            while let Some(((x, y), dist)) = queue.pop_front() {
                if grid.cells[y][x] == '#' || ids[y][x].is_some() {
                    continue;
                }

                ids[y][x] = Some((sub_idx, next_id));
                next_id += 1;
                sub_dists_to_end.push(dist);

                queue.push_back(((x - 1, y), dist + 1));
                queue.push_back(((x + 1, y), dist + 1));
                queue.push_back(((x, y - 1), dist + 1));
                queue.push_back(((x, y + 1), dist + 1));
            }
            let bit_len = (next_id - 1).ilog2() + 1;
            bit_ranges.push(BitRange {
                start: start_bit,
                end: start_bit + bit_len,
            });
            start_bit += bit_len;
            dists_to_end.push(sub_dists_to_end);
        }

        let mut adj_list: Vec<Vec<[usize; 4]>> =
            dists_to_end.iter().map(|v| vec![[0; 4]; v.len()]).collect();
        for y in 0..ids.len() {
            for x in 0..ids[y].len() {
                if let Some(self_id) = ids[y][x] {
                    adj_list[self_id.0][self_id.1] = [
                        ids[y - 1][x].unwrap_or(self_id).1,
                        ids[y][x - 1].unwrap_or(self_id).1,
                        ids[y + 1][x].unwrap_or(self_id).1,
                        ids[y][x + 1].unwrap_or(self_id).1,
                    ];
                }
            }
        }
        Self {
            grid,
            ids,
            dists_to_end,
            adj_list,
            bit_ranges,
        }
    }

    fn find_fewest_instructions(&self) -> u64 {
        let mut res = 0;
        for pos in &self.grid.start_positions {
            if let Some(id) = self.ids[pos.1][pos.0] {
                res += self.dists_to_end[id.0][id.1];
            }
        }
        res
    }

    fn get_id(&self, positions: &[(usize, usize)]) -> usize {
        let mut id = 0;
        for p in positions {
            if let Some((part, part_id)) = self.ids[p.1][p.0] {
                id |= part_id << self.bit_ranges[part].start;
            }
        }
        id
    }

    fn get_estimate(&self, id: usize) -> u64 {
        let mut estimate = 0;
        for (i, range) in self.bit_ranges.iter().enumerate() {
            estimate = estimate.max(self.dists_to_end[i][range.extract(id)]);
        }
        estimate
    }

    fn find_fewest_broadcast_instructions(&self) -> u64 {
        let mut queue = BinaryHeap::new();
        let mut seen = HashSet::new();

        let start_id = self.get_id(&self.grid.start_positions);
        let end_id = self.get_id(&self.grid.end_positions);
        queue.push((Reverse(self.get_estimate(start_id)), 0, start_id));
        while let Some((_, dist, id)) = queue.pop() {
            if seen.contains(&id) {
                continue;
            }
            seen.insert(id);
            if id == end_id {
                return dist;
            }
            for dir in 0..4 {
                let mut next = 0;
                for (i, range) in self.bit_ranges.iter().enumerate() {
                    next |= self.adj_list[i][range.extract(id)][dir] << range.start;
                }
                queue.push((Reverse(self.get_estimate(next) + dist + 1), dist + 1, next));
            }
        }
        panic!("Could not find solution");
    }
}

#[test]
fn part1() {
    let input = include_str!("../input/day10.txt");
    let grids = Grid::parse_input(input);
    let res = grids
        .into_iter()
        .map(|grid| PreprocessedGrid::new(grid).find_fewest_instructions())
        .product::<u64>();
    assert_eq!(32281804800, res);
}

#[test]
fn part2() {
    let input = include_str!("../input/day10.txt");
    let grids = Grid::parse_input(input);
    let res = grids
        .into_iter()
        .map(|grid| PreprocessedGrid::new(grid).find_fewest_broadcast_instructions())
        .product::<u64>();
    assert_eq!(689375232, res);
}
