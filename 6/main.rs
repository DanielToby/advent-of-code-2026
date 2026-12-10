use std::collections::VecDeque;
use std::collections::{HashMap, HashSet};
use std::fs;

pub fn main() {
    let path = "../inputs/6/test.txt";
    let graph = build_graph(path);

    let part_one = part_one_attempt_two(&graph);
    println!("The answer to part one is {part_one}");
}

// Plan: (part one): Find the longest span and take the center point as the middle.

fn build_graph(path: &str) -> HashMap<i32, Vec<i32>> {
    let content = fs::read_to_string(path).expect("Failed to read input file.");
    let mut result: HashMap<i32, Vec<i32>> = HashMap::default();
    for line in content.lines().filter(|line| !line.is_empty()) {
        let (node, neighbors) = line.split_once('-').expect("Expected node-neighbors");

        let v: i32 = node.trim().parse().unwrap();
        for edge in neighbors.split(',') {
            let u: i32 = edge.trim().parse().unwrap();
            result.entry(u).or_insert_with(Vec::new).push(v);
            result.entry(v).or_insert_with(Vec::new).push(u);
        }
    }
    result
}

struct BFSResult {
    distances: HashMap<i32, usize>,
    parents: HashMap<i32, i32>,
}

fn bfs(graph: &HashMap<i32, Vec<i32>>, source: i32, exclude: &[i32]) -> BFSResult {
    let mut result = BFSResult {
        distances: HashMap::from([(source, 0)]),
        parents: HashMap::from([(source, -1)]),
    };
    let mut queue: VecDeque<i32> = VecDeque::from([source]);
    while let Some(node) = queue.pop_front() {
        for edge in &graph[&node] {
            if !result.distances.contains_key(&edge) && !exclude.contains(edge) {
                result.distances.insert(*edge, result.distances[&node] + 1);
                result.parents.insert(*edge, node);
                queue.push_back(*edge);
            }
        }
    }
    result
}

struct LongestShortestPathResult {
    a: i32,
    b: i32,
    distance: usize,
    parents: HashMap<i32, i32>,
}

fn longest_shortest_path(graph: &HashMap<i32, Vec<i32>>) -> LongestShortestPathResult {
    let mut result = LongestShortestPathResult {
        a: -1,
        b: -1,
        distance: 0,
        parents: HashMap::new(),
    };
    for &node in graph.keys() {
        let bfs_result = bfs(graph, node, &[]);
        if let Some((&neighbor, &distance)) = bfs_result.distances.iter().max_by_key(|(_, v)| *v) {
            if distance > result.distance {
                result = LongestShortestPathResult {
                    a: node,
                    b: neighbor,
                    distance,
                    parents: bfs_result.parents.clone(),
                }
            }
        };
    }
    result
}

fn _part_one_attempt_one(graph: &HashMap<i32, Vec<i32>>) -> i32 {
    let lsp = longest_shortest_path(graph);
    let mut chain: Vec<i32> = Vec::from([lsp.b]);
    let mut parent = lsp.b;
    while parent != lsp.a {
        chain.push(lsp.parents[&parent]);
        parent = lsp.parents[&parent];
    }
    println!("Chain: {:?}", chain);
    chain[lsp.distance / 2]
}

fn part_one_attempt_two(graph: &HashMap<i32, Vec<i32>>) -> i32 {
    // As it turns out, the grid must be a square and every node in the square is filled.
    // So this turns into identifying the corners of the square and finding the shortest path
    // between diagonal corners that excludes the two other corners, since traversing through those
    // produces an equal length path.

    let corners: Vec<i32> = graph
        .iter()
        .filter(|(_, edges)| edges.len() == 2)
        .map(|(node, _)| *node)
        .collect();
    assert_eq!(corners.len(), 4);

    // Find opposite corners
    let first_corner = corners.iter().next().expect("Expected a corner.");
    let bfs_from_corner = bfs(&graph, *first_corner, &[]);
    let opposite_corner = bfs_from_corner
        .distances
        .iter()
        .max_by_key(|(_, distance)| *distance)
        .expect("Expected opposite corner")
        .0;

    // Rerun BFS excluding remaining corners
    let remaining_corners: Vec<i32> = corners
        .iter()
        .filter(|&n| n != first_corner && n != opposite_corner)
        .copied()
        .collect();
    let bfs_excluding_remaining_corners = bfs(&graph, *first_corner, &remaining_corners);

    // Rebuild the path by walking through parents, stopping at distance / 2.
    let distance = bfs_excluding_remaining_corners.distances[opposite_corner];
    let mut parent = *opposite_corner;
    let mut step = 0;
    while &parent != first_corner && step != distance / 2 {
        parent = bfs_excluding_remaining_corners.parents[&parent];
        step += 1;
    }

    parent
}
