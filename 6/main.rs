use advent_of_code_2026::println_timed;
use itertools::Itertools;
use std::collections::VecDeque;
use std::collections::{HashMap, HashSet};
use std::fs;

pub fn main() {
    let path = "../inputs/6/input.txt";
    let graph = build_graph(path);

    println_timed(|| {
        let part_one = part_one(&graph);
        print!("Part one: {part_one}");
    });

    println_timed(|| {
        let part_two = part_two(&graph);
        print!("Part two: ({}, {})", part_two.label_x, part_two.label_y);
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
    distances: HashMap<i32, usize>,
}

fn bfs(graph: &HashMap<i32, Vec<i32>>, source: i32) -> BFSResult {
    let mut result = BFSResult {
        distances: HashMap::from([(source, 0)]),
    };
    let mut queue: VecDeque<i32> = VecDeque::from([source]);
    while let Some(node) = queue.pop_front() {
        for edge in &graph[&node] {
            if !result.distances.contains_key(&edge) {
                result.distances.insert(*edge, result.distances[&node] + 1);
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

fn part_one(graph: &HashMap<i32, Vec<i32>>) -> i32 {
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
    let middle_points: Vec<i32> = a_b_equidistant
        .into_iter()
        .filter(|node| b_c_equidistant.contains(&node))
        .collect();
    assert_eq!(middle_points.len(), 1);
    middle_points[0]
}

// For part two my plan is to just pick a random corner, use its two adjacent corners to represent
// two relative axes, identify the one for which the x-offset of every point is equal, and use
// that offset (based on the "label.x") to describe a coordinate_system.x. Then repeat for Y and
// apply that coordinate system to the relative location of the point to be solved for.

#[derive(Clone)]
struct Axis {
    a: i32,
    b: i32,
}

#[derive(Clone)]
struct AxisAndOffset {
    axis: Axis,
    offset: isize,
}

struct CoordinateSystem {
    x: AxisAndOffset,
    y: AxisAndOffset,
}

fn distance_from_axis(cb: &HashMap<i32, BFSResult>, axis: &Axis, node: i32) -> usize {
    let da = cb[&axis.a].distances[&node];
    let db = cb[&axis.b].distances[&node];
    let len = cb[&axis.a].distances[&axis.b];
    (da + len - db) / 2
}

struct KnownPoint {
    n: i32,
    label_x: usize,
    label_y: usize,
}

fn x_offset(
    corner_bfs_results: &HashMap<i32, BFSResult>,
    axis: &Axis,
    point: &KnownPoint,
) -> isize {
    point
        .label_x
        .checked_signed_diff(distance_from_axis(&corner_bfs_results, &axis, point.n))
        .expect("Integer Overflow.")
}

fn y_offset(
    corner_bfs_results: &HashMap<i32, BFSResult>,
    axis: &Axis,
    point: &KnownPoint,
) -> isize {
    point
        .label_y
        .checked_signed_diff(distance_from_axis(&corner_bfs_results, &axis, point.n))
        .expect("Integer Overflow.")
}

fn get_coordinate_system(
    corner_bfs_results: &HashMap<i32, BFSResult>,
    relative_x_axis: &Axis,
    relative_y_axis: &Axis,
    points: &[KnownPoint],
) -> Option<CoordinateSystem> {
    // Either the offset (the difference between the label_x and the relative_x) are the same for
    // every point, or they're different.

    let all_x_offsets_equal_relative_x = points
        .iter()
        .map(|p| x_offset(corner_bfs_results, &relative_x_axis, p))
        .all_equal();

    let all_y_offsets_equal_relative_x = points
        .iter()
        .map(|p| y_offset(corner_bfs_results, &relative_x_axis, p))
        .all_equal();

    let all_x_offsets_equal_relative_y = points
        .iter()
        .map(|p| x_offset(corner_bfs_results, &relative_y_axis, p))
        .all_equal();

    let all_y_offsets_equal_relative_y = points
        .iter()
        .map(|p| y_offset(corner_bfs_results, &relative_y_axis, p))
        .all_equal();

    let is_relative_cs = all_x_offsets_equal_relative_x && all_y_offsets_equal_relative_y;
    let is_inverted_cs = all_x_offsets_equal_relative_y && all_y_offsets_equal_relative_x;

    if is_relative_cs {
        Some(CoordinateSystem {
            x: AxisAndOffset {
                axis: relative_x_axis.clone(),
                offset: x_offset(corner_bfs_results, &relative_x_axis, &points[0]),
            },
            y: AxisAndOffset {
                axis: relative_y_axis.clone(),
                offset: y_offset(corner_bfs_results, &relative_y_axis, &points[0]),
            },
        })
    } else if is_inverted_cs {
        Some(CoordinateSystem {
            x: AxisAndOffset {
                axis: relative_y_axis.clone(),
                offset: y_offset(corner_bfs_results, &relative_y_axis, &points[0]),
            },
            y: AxisAndOffset {
                axis: relative_x_axis.clone(),
                offset: x_offset(corner_bfs_results, &relative_x_axis, &points[0]),
            },
        })
    } else {
        None
    }
}

fn part_two(graph: &HashMap<i32, Vec<i32>>) -> KnownPoint {
    let corners: Vec<i32> = graph
        .iter()
        .filter(|(_, e)| e.len() == 2)
        .map(|(n, _)| *n)
        .collect();
    let cb: HashMap<i32, BFSResult> = corners.iter().map(|&n| (n, bfs(graph, n))).collect();

    let points = [
        KnownPoint {
            n: 1,
            label_x: 47,
            label_y: 30,
        },
        KnownPoint {
            n: 2,
            label_x: 29,
            label_y: 59,
        },
        KnownPoint {
            n: 3,
            label_x: 56,
            label_y: 35,
        },
    ];

    let cs = corners
        .iter()
        .find_map(|&o| {
            let mut adj: Vec<i32> = corners.iter().copied().filter(|&c| c != o).collect();
            adj.sort_by_key(|c| cb[&o].distances[c]);
            get_coordinate_system(
                &cb,
                &Axis { a: o, b: adj[0] },
                &Axis { a: o, b: adj[1] },
                &points,
            )
        })
        .expect("No origin corner fits the known points.");

    let unknown_point = 2026;
    let unknown_relative_x = distance_from_axis(&cb, &cs.x.axis, unknown_point);
    let unknown_relative_y = distance_from_axis(&cb, &cs.y.axis, unknown_point);

    KnownPoint {
        n: unknown_point,
        label_x: unknown_relative_x
            .checked_add_signed(cs.x.offset)
            .expect("Expected positive label."),
        label_y: unknown_relative_y
            .checked_add_signed(cs.y.offset)
            .expect("Expected positive label."),
    }
}
