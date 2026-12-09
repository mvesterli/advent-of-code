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

#[derive(Debug)]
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
                    self.insert_char(col, row, self.data[row][col]);
                }
            }
        }
    }

    fn insert_char(&mut self, x: usize, y: usize, c: char) -> Vec<(usize, usize)> {
        self.data[y][x] = c;
        let dir = get_dir(c);

        let mut neighbors = Vec::new();
        for dir in dir.iter() {
            if let Some((x, y)) = self.neighbor(x, y, dir) {
                self.options[y][x] |= reverse_dir(dir);
                neighbors.push((x, y));
            }
        }
        for dir in (!dir).iter() {
            if let Some((x, y)) = self.neighbor(x, y, dir) {
                self.blocked[y][x] |= reverse_dir(dir);
                neighbors.push((x, y));
            }
        }
        neighbors
    }

    fn neighbor(&self, x: usize, y: usize, dir: Dir) -> Option<(usize, usize)> {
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

    fn get(&self, x: usize, y: usize) -> char {
        self.data[y][x]
    }

    fn get_options(&self, x: usize, y: usize) -> (Dir, Dir) {
        (self.options[y][x], self.blocked[y][x])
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

#[test]
fn part1() {
    let input = include_str!("../input/day9.txt");
    let mut grid = Grid::from_data(input.lines().map(|l| l.chars().collect()).collect());

    let mut queue = VecDeque::new();
    for row in 0..grid.height {
        for col in 0..grid.width {
            queue.push_back((col, row));
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        if grid.get(x, y) == '.' {
            let (options, blocked) = grid.get_options(x, y);
            if let Some(t) = find_token(options, blocked) {
                for n in grid.insert_char(x, y, t) {
                    queue.push_back(n);
                }
            }
        }
    }

    let mut res = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            res += token_cost(grid.get(x, y)) as usize * (1 + y + 1000 * x);
        }
    }
    assert_eq!(0, res);
}
