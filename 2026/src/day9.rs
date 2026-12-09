#![cfg(test)]

use std::collections::VecDeque;

use bitflags::bitflags;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Dir: u8 {
        const Left = 1;
        const Up = 2;
        const Right = 4;
        const Down = 8;
    }
}

fn reverse_dir(dir: Dir) -> Dir {
    match dir {
        Dir::Left => Dir::Right,
        Dir::Up => Dir::Down,
        Dir::Right => Dir::Left,
        Dir::Down => Dir::Up,
        _ => panic!("Only allowed for pure dirs"),
    }
}

fn get_dir(token: char) -> Dir {
    match token {
        '#' => Dir::empty(),
        '|' => Dir::Up | Dir::Down,
        '-' => Dir::Left | Dir::Right,
        'L' => Dir::Up | Dir::Right,
        '7' => Dir::Down | Dir::Left,
        'J' => Dir::Up | Dir::Left,
        'F' => Dir::Down | Dir::Right,
        _ => panic!("Invalid token"),
    }
}

fn token_cost(token: char) -> i32 {
    match token {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn tokens() -> [char; 6] {
    ['|', '-', 'L', '7', 'J', 'F']
}

#[derive(Clone, Debug)]
struct Grid {
    width: usize,
    height: usize,
    data: Vec<Vec<char>>,
    options: Vec<Vec<Dir>>,
    blocked: Vec<Vec<Dir>>,
}

impl Grid {
    fn from_data(data: Vec<Vec<char>>) -> Self {
        let width = data[0].len();
        let height = data.len();
        let mut res = Self {
            width: width,
            height: height,
            data,
            options: vec![vec![Dir::empty(); width]; height],
            blocked: vec![vec![Dir::empty(); width]; height],
        };
        res.fill_edges();
        res.fill_from_preexisting();
        res
    }

    fn fill_edges(&mut self) {
        for row in 0..self.height {
            self.blocked[row][0] |= Dir::Left;
            self.blocked[row][self.width - 1] |= Dir::Right;
        }
        for col in 0..self.width {
            self.blocked[0][col] |= Dir::Up;
            self.blocked[self.height - 1][col] |= Dir::Down;
        }
    }

    fn fill_from_preexisting(&mut self) {
        for row in 0..self.height {
            for col in 0..self.width {
                if self.data[row][col] != '.' {
                    self.insert_char((col, row), self.data[row][col]);
                }
            }
        }
    }

    fn insert_char(&mut self, (x, y): (usize, usize), c: char) -> Vec<(usize, usize)> {
        self.data[y][x] = c;
        let dir = get_dir(c);

        let mut neighbors = Vec::new();
        for dir in dir.iter() {
            if let Some((x, y)) = self.neighbor((x, y), dir) {
                self.options[y][x] |= reverse_dir(dir);
                neighbors.push((x, y));
            }
        }
        for dir in (!dir).iter() {
            if let Some((x, y)) = self.neighbor((x, y), dir) {
                self.blocked[y][x] |= reverse_dir(dir);
                neighbors.push((x, y));
            }
        }
        neighbors
    }

    fn neighbor(&self, (x, y): (usize, usize), dir: Dir) -> Option<(usize, usize)> {
        let x = x as i32;
        let y = y as i32;
        let delta = match dir {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
            _ => panic!("Only allowed for pure dirs"),
        };
        if self.is_inside(x + delta.0, y + delta.1) {
            Some(((x + delta.0) as usize, (y + delta.1) as usize))
        } else {
            None
        }
    }

    fn is_inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32
    }

    fn fill_known(&mut self) {
        let mut queue = VecDeque::new();
        for row in 0..self.height {
            for col in 0..self.width {
                queue.push_back((col, row));
            }
        }
        self.fill(queue);
    }

    fn fill(&mut self, mut queue: VecDeque<(usize, usize)>) -> Vec<(usize, usize)> {
        let mut inserted = Vec::new();
        while let Some((x, y)) = queue.pop_front() {
            if self.data[y][x] == '.' {
                let options = self.options[y][x];
                let blocked = self.blocked[y][x];
                if let Some(t) = find_token(options, blocked) {
                    inserted.push((x, y));
                    for n in self.insert_char((x, y), t) {
                        queue.push_back(n);
                    }
                }
            }
        }
        inserted
    }

    fn fill_single(&mut self, pos: (usize, usize), token: char) -> Vec<(usize, usize)> {
        let mut queue = VecDeque::new();
        for c in self.insert_char(pos, token) {
            queue.push_back(c);
        }
        self.fill(queue)
    }

    fn can_fill_single(&mut self, (x, y): (usize, usize), token: char) -> bool {
        let mut copy = self.clone();
        let inserted = copy.fill_single((x, y), token);
        let mut connected_groups = vec![vec![-1; self.width]; self.height];
        let mut next_id = 1;
        for pos in inserted {
            if connected_groups[pos.1][pos.0] == -1 {
                let is_open = copy.fill_connected_group(pos, &mut connected_groups, next_id);
                if !is_open {
                    return self.is_fully_connected(&connected_groups, next_id);
                }
                next_id += 1;
            }
        }
        true
    }

    fn is_fully_connected(&self, connected: &Vec<Vec<i32>>, id: i32) -> bool {
        for y in 0..self.height {
            for x in 0..self.width {
                if self.data[y][x] != '#' && connected[y][x] != id {
                    return false;
                }
            }
        }
        true
    }

    fn try_fill(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                if self.data[y][x] == '.' {
                    let options: Vec<char> = get_options(self.options[y][x], self.blocked[y][x])
                        .iter()
                        .copied()
                        .filter(|t| self.can_fill_single((x, y), *t))
                        .collect();
                    if options.len() == 1 {
                        self.fill_single((x, y), options[0]);
                    }
                }
            }
        }
    }

    fn fill_connected_group(
        &self,
        pos: (usize, usize),
        visited: &mut Vec<Vec<i32>>,
        id: i32,
    ) -> bool {
        let mut queue = VecDeque::new();
        queue.push_back(pos);
        let mut open = false;
        while let Some((x, y)) = queue.pop_front() {
            if self.data[y][x] == '.' {
                open = true;
            } else if visited[y][x] == -1 {
                visited[y][x] = id;
                for dir in get_dir(self.data[y][x]) {
                    queue.push_back(self.neighbor((x, y), dir).unwrap());
                }
            }
        }
        open
    }

    fn cost(&self) -> usize {
        let mut res = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                res += token_cost(self.data[y][x]) as usize * (1 + y + 1000 * x);
            }
        }
        res
    }
}

fn find_token(options: Dir, blocked: Dir) -> Option<char> {
    for t in tokens() {
        let dir = get_dir(t);
        if !blocked.intersects(dir) {
            if options == dir || blocked == !dir {
                return Some(t);
            }
        }
    }
    None
}

fn get_options(options: Dir, blocked: Dir) -> Vec<char> {
    tokens()
        .iter()
        .copied()
        .filter(|&t| {
            let dir = get_dir(t);
            !blocked.intersects(dir) && dir.contains(options)
        })
        .collect()
}

#[test]
fn part1() {
    let input = include_str!("../input/day9.txt");
    let mut grid = Grid::from_data(input.lines().map(|l| l.chars().collect()).collect());
    grid.fill_known();

    assert_eq!(7987654246, grid.cost());
}

#[test]
fn part2() {
    let input = include_str!("../input/day9.txt");
    let mut grid = Grid::from_data(input.lines().map(|l| l.chars().collect()).collect());
    grid.fill_known();
    grid.try_fill();
    grid.try_fill();
    grid.try_fill();
    assert_eq!(8697144750, grid.cost());
}
