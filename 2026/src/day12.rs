#![cfg(test)]

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum NodeType {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Node {
    kind: NodeType,
    x: usize,
    y: usize,
}

impl Node {
    fn is_edge(&self, side_len: usize) -> bool {
        match self.kind {
            NodeType::Vertical => self.y == 0 || self.y == side_len,
            NodeType::Horizontal => self.x == 0 || self.x == side_len,
        }
    }

    fn sides(x: usize, y: usize) -> [Node; 4] {
        [
            Node {
                kind: NodeType::Horizontal,
                x,
                y,
            },
            Node {
                kind: NodeType::Horizontal,
                x: x + 1,
                y,
            },
            Node {
                kind: NodeType::Vertical,
                x,
                y,
            },
            Node {
                kind: NodeType::Vertical,
                x,
                y: y + 1,
            },
        ]
    }

    fn offset(&self, x: usize, y: usize) -> Self {
        Self {
            kind: self.kind,
            x: self.x + x,
            y: self.y + y,
        }
    }
}

#[derive(Clone)]
struct Graph {
    side_len: usize,
    nodes: HashMap<Node, Vec<(Node, u64)>>,
}

impl Graph {
    fn new(side_len: usize) -> Self {
        Self {
            side_len,
            nodes: HashMap::new(),
        }
    }

    fn insert(&mut self, from: Node, to: Node, dist: u64) {
        self.nodes
            .entry(from)
            .or_insert(Vec::new())
            .push((to, dist));
    }

    fn offset_into(&self, res: &mut Graph, x: usize, y: usize) {
        for (node, neighbors) in &self.nodes {
            for adj in neighbors {
                res.insert(node.offset(x, y), adj.0.offset(x, y), adj.1);
            }
        }
    }

    fn find_edge_dists(&self, start: Node) -> Vec<(Node, u64)> {
        let mut queue = BinaryHeap::new();
        queue.push((Reverse(0), start));
        let mut dists = HashMap::new();

        while let Some((dist, node)) = queue.pop() {
            if dists.contains_key(&node) || !self.nodes.contains_key(&node) {
                continue;
            }
            dists.insert(node, dist.0);
            for neighbor in &self.nodes[&node] {
                queue.push((Reverse(dist.0 + neighbor.1), neighbor.0));
            }
        }
        dists
            .into_iter()
            .filter(|(n, _)| *n != start && n.is_edge(self.side_len))
            .collect()
    }

    fn reduce(&self) -> Graph {
        let mut all_dists = Graph::new(self.side_len);
        for node in self.nodes.keys() {
            if node.is_edge(self.side_len) {
                let dists = self.find_edge_dists(*node);
                for (n, dist) in dists {
                    all_dists.insert(*node, n, dist);
                }
            }
        }
        all_dists
    }

    fn find_path_length(&self) -> u64 {
        let mut min = u64::MAX;
        for node in self.nodes.keys() {
            if node.x == 0 && node.kind == NodeType::Horizontal {
                let dists = self.find_edge_dists(*node);
                for (other, dist) in dists {
                    if other.x == self.side_len && node.kind == NodeType::Horizontal {
                        min = min.min(dist);
                    }
                }
            }
        }
        min
    }
}

#[derive(Debug)]
struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

impl Room {
    fn parse(input: &str) -> Vec<Self> {
        fn create_grid(text: &str) -> Vec<Vec<char>> {
            text.lines().map(|l| l.chars().collect()).collect()
        }
        let parts: Vec<_> = input.split("\r\n\r\n").collect();
        let mut rooms = Vec::new();
        for i in 0..parts.len() / 3 {
            rooms.push(Room {
                name: parts[3 * i].trim().chars().nth(6).unwrap(),
                recursive: create_grid(parts[3 * i + 1]),
                mundane: create_grid(parts[3 * i + 2]),
            });
        }
        rooms
    }

    fn create_mundane_graph(&self) -> Graph {
        let mut graph = Graph::new(self.mundane.len());
        for (y, row) in self.mundane.iter().enumerate() {
            for (x, c) in row.iter().enumerate() {
                if *c == '.' {
                    for side in Node::sides(x, y) {
                        for other in Node::sides(x, y) {
                            if side != other {
                                graph.insert(side, other, 1);
                            }
                        }
                    }
                }
            }
        }
        graph
    }

    fn create_recursive_graph(&self, room_graphs: &HashMap<char, Graph>) -> Graph {
        let side_len = room_graphs.values().next().unwrap().side_len * self.mundane.len();
        let mut graph = Graph::new(side_len);
        for (y, row) in self.recursive.iter().enumerate() {
            for (x, c) in row.iter().enumerate() {
                let inner = room_graphs.get(c).unwrap();
                inner.offset_into(&mut graph, x * inner.side_len, y * inner.side_len);
            }
        }
        graph
    }
}

#[test]
fn part1() {
    let input = include_str!("../input/day12.txt");
    let rooms = Room::parse(input);

    let mut graphs = HashMap::new();
    for room in &rooms {
        let graph = room.create_mundane_graph();
        graphs.insert(room.name, graph.reduce());
    }
    for _ in 0..9 {
        let mut new_graphs = HashMap::new();
        for room in &rooms {
            let graph = room.create_recursive_graph(&graphs).reduce();
            new_graphs.insert(room.name, graph);
        }
        graphs = new_graphs;
    }

    let res = graphs.get(&'T').unwrap().find_path_length() - 1;
    assert_eq!(902990780103374, res);
}
