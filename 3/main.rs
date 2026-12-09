use advent_of_code_2026::timed;
use std::cmp::min;
use std::collections::HashSet;
use std::fs;

pub fn main() {
    let path = "../inputs/3/input.txt";
    let content = fs::read_to_string(path).expect("Failed to read input file.");

    let part_one_answer = timed("Part one", || part_one(&content));
    println!("The answer to part one is {part_one_answer}");

    let part_two_answer = timed("Part two", || part_two(&content));
    println!("The answer to part two is {part_two_answer}");
}

// Plan (part one): The grid will be represented as a 2D array of bools. It has a "width" and a "height".
//                  The high level plan is to traverse the entire grid, and for each cell, increment a "box_length"
//                  from 1 to min(width-i, height-j). If the value of the 2D array at all four locations is `true`,
//                  increment the count.

fn build_grid(content: &str) -> Vec<Vec<bool>> {
    content
        .trim()
        .split('\n')
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

fn part_one(content: &str) -> usize {
    let grid = build_grid(content);
    let height = grid.len();
    assert!(height > 0);
    let width = grid[0].len();
    assert!(width > 0);
    assert!(grid.iter().all(|row| row.len() == width));

    let mut result: usize = 0;
    for i in 0..height - 1 {
        for j in 0..width - 1 {
            for k in 1..min(width - j, height - i) {
                if grid[i][j] && grid[i + k][j] && grid[i][j + k] && grid[i + k][j + k] {
                    result += 1;
                }
            }
        }
    }
    result
}

// Plan (part two): Another way to find squares is to iterate through the "on squares", and find the first segment in
//                  the box by identifying another on-square. The "transform" described by the offset in X and Y
//                  will be the same (once rotated right) for the other two points in the box. This method of
//                  identifying boxes is rotation-independent.
//
//                  As an optimization, we can narrow the search space by only searching for the second point in the
//                  area to the right and down from the first. This is possible because we are visiting every on-square
//                  in the outer loop.
//
//                  Duplicates are prevented by storing the top-segment of each square in a HashSet. Though
//                  boxes can certainly overlap, they won't share a specific (in this case top) segment.
//                  It's  obtained via the derived lexicographic compare (PartialOrd).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Ord, PartialOrd)]
struct Point2D {
    x: usize,
    y: usize,
}

#[derive(Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Segment2D {
    left: Point2D,
    right: Point2D,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Transform2D {
    x: i32,
    y: i32,
}

fn get_on_cells(grid: &[Vec<bool>]) -> Vec<Point2D> {
    let mut result: Vec<Point2D> = Vec::default();
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if grid[i][j] {
                result.push(Point2D { x: j, y: i })
            }
        }
    }
    result
}

fn apply_tx(start: &Point2D, tx: &Transform2D) -> Option<Point2D> {
    Some(Point2D {
        x: start.x.checked_add_signed(isize::try_from(tx.x).ok()?)?,
        y: start.y.checked_add_signed(isize::try_from(tx.y).ok()?)?,
    })
}

fn to_i32(v: usize) -> i32 {
    i32::try_from(v).expect("coordinate too large for i32")
}

fn difference(a: &Point2D, b: &Point2D) -> Transform2D {
    Transform2D {
        x: to_i32(b.x) - to_i32(a.x),
        y: to_i32(b.y) - to_i32(a.y),
    }
}

fn in_bounds(pt: &Point2D, bounds: &Point2D) -> bool {
    pt.x < bounds.x && pt.y < bounds.y
}

fn rotate_clockwise(tx: &Transform2D) -> Transform2D {
    Transform2D { x: -tx.y, y: tx.x }
}

fn top_segment(mut items: [Point2D; 4]) -> Segment2D {
    items.sort_unstable();
    let [first, second, _, _] = items;
    Segment2D {
        left: first,
        right: second,
    }
}

fn part_two(content: &str) -> usize {
    let grid = build_grid(content);
    let height = grid.len();
    assert!(height > 0);
    let width = grid[0].len();
    assert!(width > 0);
    assert!(grid.iter().all(|row| row.len() == width));
    let bounds = Point2D {
        x: width,
        y: height,
    };

    let on_cells = get_on_cells(&grid);
    let mut boxes: HashSet<Segment2D> = HashSet::default();
    for first_point in &on_cells {
        let candidates = on_cells.iter().filter(|c| {
            *c != first_point
                && first_point.x <= c.x
                && c.x < width
                && first_point.y <= c.y
                && c.y < height
        });
        for second_point in candidates {
            let tx_to_second = difference(first_point, second_point);
            let tx_to_third = rotate_clockwise(&tx_to_second);
            let tx_to_fourth = rotate_clockwise(&tx_to_third);

            let Some(third_point) = apply_tx(second_point, &tx_to_third) else {
                continue;
            };
            let Some(fourth_point) = apply_tx(&third_point, &tx_to_fourth) else {
                continue;
            };

            let top_segment = top_segment([*first_point, *second_point, third_point, fourth_point]);
            if in_bounds(&third_point, &bounds)
                && in_bounds(&fourth_point, &bounds)
                && grid[third_point.y][third_point.x]
                && grid[fourth_point.y][fourth_point.x]
                && !boxes.contains(&top_segment)
            {
                boxes.insert(top_segment);
            }
        }
    }
    boxes.len()
}
