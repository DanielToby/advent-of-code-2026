use advent_of_code_2026::println_timed;
use std::collections::{HashMap, HashSet};
use std::collections::VecDeque;
use std::fs;

pub fn main() {
    let path = "../inputs/6/input.txt";
    let graph = build_graph(path);

    println_timed(|| {
        let part_one = part_one_attempt_two(&graph);
        print!("Part one: {part_one}");
    });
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
    source: i32,
    distances: HashMap<i32, usize>,
    parents: HashMap<i32, i32>,
}

fn bfs(graph: &HashMap<i32, Vec<i32>>, source: i32) -> BFSResult {
    let mut result = BFSResult {
        source,
        distances: HashMap::from([(source, 0)]),
        parents: HashMap::from([(source, -1)]),
    };
    let mut queue: VecDeque<i32> = VecDeque::from([source]);
    while let Some(node) = queue.pop_front() {
        for edge in &graph[&node] {
            if !result.distances.contains_key(&edge) {
                result.distances.insert(*edge, result.distances[&node] + 1);
                result.parents.insert(*edge, node);
                queue.push_back(*edge);
            }
        }
    }
    result
}

// Returns the points for which the distance is the same from either starting point.
fn equidistant_points(
    a_distances: &HashMap<i32, usize>,
    b_distances: &HashMap<i32, usize>,
) -> HashSet<i32> {
    a_distances
        .iter()
        .filter(|(point, distance)| **distance == b_distances[&point])
        .map(|(point, _)| *point)
        .collect()
}

fn part_one_attempt_two(graph: &HashMap<i32, Vec<i32>>) -> i32 {
    // As it turns out, the grid must be a square and every node in the square is filled.
    // So this turns into identifying the corners of the square and running BFS on three of them.
    // Return the point for which all three corner distances are equal in all three BFS results.

    let corner_bfs_results: Vec<BFSResult> = graph
        .iter()
        .filter(|(_, edges)| edges.len() == 2)
        .take(3)
        .map(|(node, _)| bfs(&graph, *node))
        .collect();

    let a_b_equidistant = equidistant_points(
        &corner_bfs_results[0].distances,
        &corner_bfs_results[1].distances,
    );
    let b_c_equidistant = equidistant_points(
        &corner_bfs_results[1].distances,
        &corner_bfs_results[2].distances,
    );
    let middle_points: Vec<i32> = a_b_equidistant.into_iter().filter(|node| b_c_equidistant.contains(&node)).collect();
    assert_eq!(middle_points.len(), 1);
    middle_points[0]
}
