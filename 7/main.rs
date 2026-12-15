use advent_of_code_2026::println_timed;
use itertools::Itertools;
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::rc::Rc;

pub fn main() {
    let path = "../inputs/7/input.txt";
    let content = fs::read_to_string(path).expect("Failed to read input file.");
    let lines: Vec<&str> = content.lines().filter(|x| !x.is_empty()).collect();

    println_timed(|| {
        let part_one = part_one(&lines);
        println!("The answer to part one is [{}, {}]", part_one.x, part_one.y)
    });

    println_timed(|| {
        let part_two = part_two(&lines);
        println!("The answer to part two is [{}, {}]", part_two.x, part_two.y)
    });
}

// Plan (part one): This is a matter of evaluating chains of expressions represented as trees,
//                  where the inner nodes of the tree are expressions assigned to a variable, and
//                  the leaves are variables assigned to plain points. There is one root: SHOVEL.

fn split_once_or_panic<'a>(input: &'a str, delimiter: &str) -> (&'a str, &'a str) {
    input
        .split_once(delimiter)
        .unwrap_or_else(|| panic!("Failed to parse : {input}"))
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Offset2D {
    x: i32,
    y: i32,
}

impl Offset2D {
    fn from_string(as_string: &str) -> Self
    where
        Self: Sized,
    {
        let (left, right) = split_once_or_panic(as_string, ",");
        Offset2D {
            x: left.parse().unwrap(),
            y: right.parse().unwrap(),
        }
    }

    fn scaled(&self, by: i32) -> Offset2D {
        Offset2D {
            x: self.x * by,
            y: self.y * by,
        }
    }

    fn halved(&self) -> Offset2D {
        Offset2D {
            x: self.x / 2,
            y: self.y / 2,
        }
    }

    fn add(&self, other: Offset2D) -> Offset2D {
        Offset2D {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Point2D {
    x: i32,
    y: i32,
}

impl Point2D {
    fn offset(&self, offset: &Offset2D) -> Point2D {
        Point2D {
            x: self.x + offset.x,
            y: self.y + offset.y,
        }
    }

    fn measure_offset(&self, other: &Point2D) -> Offset2D {
        Offset2D {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    fn from_string(as_string: &str) -> Self
    where
        Self: Sized,
    {
        let (left, right) = split_once_or_panic(as_string, ",");
        Point2D {
            x: left.parse().unwrap(),
            y: right.parse().unwrap(),
        }
    }
}

trait Expression {
    fn evaluate(&self) -> Point2D;
}

struct At {
    point: Point2D,
}

impl Expression for At {
    fn evaluate(&self) -> Point2D {
        self.point.clone()
    }
}

struct From {
    variable: Rc<dyn Expression>,
    offset: Offset2D,
    cached: OnceCell<Point2D>,
}

impl Expression for From {
    fn evaluate(&self) -> Point2D {
        self.cached
            .get_or_init(|| self.variable.evaluate().offset(&self.offset))
            .clone()
    }
}

// A ----- X ----- B
// X is between A and B.
// A is offset_from(X, B) from X.
// B is offset_from(X, A) from X.

struct FromComputed {
    variable: Rc<dyn Expression>,
    offset_from: Rc<dyn Expression>,
    offset_to: Rc<dyn Expression>,
    cached: OnceCell<Point2D>,
}

impl Expression for FromComputed {
    fn evaluate(&self) -> Point2D {
        self.cached
            .get_or_init(|| {
                let offset = self
                    .offset_from
                    .evaluate()
                    .measure_offset(&self.offset_to.evaluate());
                self.variable.evaluate().offset(&offset)
            })
            .clone()
    }
}

struct Between {
    a: Rc<dyn Expression>,
    b: Rc<dyn Expression>,
    cached: OnceCell<Point2D>,
}

impl Expression for Between {
    fn evaluate(&self) -> Point2D {
        self.cached
            .get_or_init(|| {
                let a = self.a.evaluate();
                let b = self.b.evaluate();
                Point2D {
                    x: (a.x + b.x) / 2,
                    y: (a.y + b.y) / 2,
                }
            })
            .clone()
    }
}

fn parse_expression_tree(
    parsed: &mut HashMap<String, Rc<dyn Expression>>,
    instructions: &HashMap<String, String>,
    key: &str,
) -> Rc<dyn Expression> {
    if let Some(existing) = parsed.get(key) {
        return Rc::clone(existing);
    }

    let instruction = instructions
        .get(key)
        .unwrap_or_else(|| panic!("No instruction defines {key:?}"));

    let (_, expression) = split_once_or_panic(instruction, "is ");
    let node: Rc<dyn Expression> = if expression.contains("at") {
        let (_, point) = split_once_or_panic(expression, "at ");
        Rc::new(At {
            point: Point2D::from_string(point),
        })
    } else if expression.contains("from") {
        let (offset, variable) = split_once_or_panic(expression, " from ");
        Rc::new(From {
            variable: parse_expression_tree(parsed, instructions, variable),
            offset: Offset2D::from_string(offset),
            cached: OnceCell::new(),
        })
    } else if expression.contains("between") {
        let (_, between_expression) = split_once_or_panic(expression, "between ");
        let (left, right) = split_once_or_panic(between_expression, " and ");

        Rc::new(Between {
            a: parse_expression_tree(parsed, instructions, left),
            b: parse_expression_tree(parsed, instructions, right),
            cached: OnceCell::new(),
        })
    } else {
        panic!("Unexpected expression: {expression}")
    };

    parsed.insert(key.to_string(), Rc::clone(&node));
    node
}

fn part_one(lines: &[&str]) -> Point2D {
    let instructions: HashMap<String, String> = lines
        .iter()
        .map(|str| {
            let as_string = str.to_string();
            let (key, _) = split_once_or_panic(&as_string, " is ");
            (key.to_string(), as_string)
        })
        .collect();

    let mut parsed = HashMap::new();
    let shovel = parse_expression_tree(&mut parsed, &instructions, "SHOVEL");
    shovel.evaluate()
}

// Plan (part two): The missing "H is" instruction is a clue that we need to be inserting a bunch of
//                  new expressions whenever we find out a fact. For instance, if B is offset by
//                  [2, 3] from A, A is also offset [-2, 3] from B. There are several more such
//                  implied expressions for "Between".
//
//                  Adding a bunch of generated expressions also makes me realize that there can be
//                  many possible approaches for solving a variable, and only some of them will
//                  resolve to a point.
//
//                  How do we know when we're done parsing the instructions for a variable, if
//                  exploring other ones can affect what we know? They don't fall neatly under a key
//                  anymore.
//
//                      A is between B and C
//
//                  It definitely establishes a relationship between B and C: both are 2(a,c) or
//                  2(a, b) away from each other. So this relates these groups to each other, and if
//                  any two are solved, the group is solved.
//
//                  Aha!! We need a data structure representing the adjacencies (offsets) between
//                  points, and for each NamedPoint, to store in it an optional value. If a group
//                  contains a solved for point, the group is solved.
//                  Another data structure can be used to represent the connections between groups.
//                  These are represented by three points, where each one may belong to a distinct
//                  group.
//
//                  let mut updated = true
//                  while updated:
//                      instructions = affected_by_query (search all connected_groups to key, filter already visited)
//
//                      For each at:
//                          Solve the point. If it hasn't been solved:
//                              Solve every adjacent point (BFS).
//                              updated = true
//                              Add to already visited.
//
//                      For each from:
//                          Connect two points. If one side is solved and the other isn't:
//                              Solve the other side (BFS).
//                              updated = true
//                              Add to already visited.
//
//                      For each unresolved between:
//                          Register three group connections, one for each affected group.
//                          updated = true
//                          Add to already visited.
//
//                      For each group connection:
//                          If two are solved, and one isn't:
//                              Solve the other (BFS).
//                              updated = true

#[derive(Clone, PartialEq, Eq, Hash)]
struct AtInstruction {
    key: String,
    point: Point2D,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct FromInstruction {
    key: String,
    offset: Offset2D,
    from: String,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct BetweenInstruction {
    key: String,
    a: String,
    b: String,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Instruction {
    At(AtInstruction),
    From(FromInstruction),
    Between(BetweenInstruction),
}

impl Instruction {
    fn key(&self) -> &str {
        match self {
            Instruction::At(a) => &a.key,
            Instruction::From(f) => &f.key,
            Instruction::Between(b) => &b.key,
        }
    }
}

fn parse_instruction(instruction: &str) -> Instruction {
    let (key, expression) = split_once_or_panic(instruction, " is ");
    if expression.starts_with("at") {
        let (_, point) = split_once_or_panic(expression, "at ");
        Instruction::At(AtInstruction {
            key: key.to_string(),
            point: Point2D::from_string(point),
        })
    } else if expression.contains("from") {
        let (offset, from) = split_once_or_panic(expression, " from ");
        Instruction::From(FromInstruction {
            key: key.to_string(),
            offset: Offset2D::from_string(offset),
            from: from.to_string(),
        })
    } else if expression.contains("between") {
        let (_, between_expression) = split_once_or_panic(expression, "between ");
        let (a, b) = split_once_or_panic(between_expression, " and ");
        Instruction::Between(BetweenInstruction {
            key: key.to_string(),
            a: a.to_string(),
            b: b.to_string(),
        })
    } else {
        panic!("Unexpected expression: {expression}")
    }
}

fn parse_instructions(lines: &[&str]) -> Vec<Instruction> {
    lines.iter().map(|line| parse_instruction(line)).collect()
}

// A ----- X ----- B
// X is between A and B.
// A is distance(X, B) from X.
// B is distance(X, A) from X.

#[derive(Clone, PartialEq)]
struct BetweenRelation {
    key: String,
    a: String,
    b: String,
}

#[derive(Clone, PartialEq)]
struct OffsetFromRelation {
    key: String,
    a: String,
    b: String,
}

#[derive(Clone, PartialEq)]
enum ThreeWayRelation {
    Between(BetweenRelation),
    OffsetFrom(OffsetFromRelation),
}

impl ThreeWayRelation {
    fn dependencies(&self) -> [&str; 2] {
        match self {
            ThreeWayRelation::Between(between) => [&between.a, &between.b],
            ThreeWayRelation::OffsetFrom(offset) => [&offset.a, &offset.b],
        }
    }

    fn try_solve(&self, points: &HashMap<String, Point2D>) -> Option<Point2D> {
        match self {
            ThreeWayRelation::Between(between) => {
                let a = points.get(&between.a)?;
                let b = points.get(&between.b)?;
                Some(Point2D {
                    x: (a.x + b.x) / 2,
                    y: (a.y + b.y) / 2,
                })
            }
            ThreeWayRelation::OffsetFrom(offset) => {
                let a = points.get(&offset.a)?;
                let b = points.get(&offset.b)?;
                Some(a.offset(&a.measure_offset(&b)))
            }
        }
    }
}

struct KeyAndOffset {
    key: String,
    offset: Offset2D,
}

fn add_edge(
    adjacencies: &mut HashMap<String, Vec<KeyAndOffset>>,
    from: &str,
    to: &str,
    offset: &Offset2D,
) {
    adjacencies
        .entry(from.to_string())
        .or_default()
        .push(KeyAndOffset {
            key: to.to_string(),
            offset: offset.clone(),
        });
    adjacencies
        .entry(to.to_string())
        .or_default()
        .push(KeyAndOffset {
            key: from.to_string(),
            offset: offset.scaled(-1),
        });
}

fn solve_group(
    points: &mut HashMap<String, Point2D>,
    adjacencies: &HashMap<String, Vec<KeyAndOffset>>,
    key: &str,
    point: Point2D,
) {
    if points.contains_key(key) {
        return;
    }
    points.insert(key.to_string(), point.clone());

    if let Some(neighbors) = adjacencies.get(key) {
        for neighbor in neighbors {
            solve_group(
                points,
                adjacencies,
                &neighbor.key,
                point.offset(&neighbor.offset),
            );
        }
    }
}

/// Returns b - a if they're in the same group.
fn a_offset_b(
    adjacencies: &HashMap<String, Vec<KeyAndOffset>>,
    a: &str,
    b: &str,
) -> Option<Offset2D> {
    let mut seen: HashSet<&str> = HashSet::default();
    let mut queue: VecDeque<(&str, Offset2D)> = VecDeque::from([(a, Offset2D { x: 0, y: 0 })]);

    while let Some((node, offset)) = queue.pop_front() {
        if node == b {
            return Some(offset);
        }
        for neighbor in adjacencies.get(node).into_iter().flatten() {
            if seen.insert(&neighbor.key) {
                queue.push_back((neighbor.key.as_str(), offset.add(neighbor.offset.clone())));
            }
        }
    }
    None
}

fn build_points(instructions: &[Instruction]) -> HashMap<String, Point2D> {
    let mut points: HashMap<String, Point2D> = HashMap::new();
    let mut adjacencies: HashMap<String, Vec<KeyAndOffset>> = HashMap::new();
    let mut relations: HashMap<String, Vec<ThreeWayRelation>> = HashMap::new();
    let mut visited: HashSet<Instruction> = HashSet::new();
    let mut updated = true;
    while updated {
        updated = false;
        for instruction in instructions {
            if visited.contains(instruction) {
                continue;
            }
            match instruction {
                Instruction::At(at) => {
                    solve_group(&mut points, &adjacencies, &at.key, at.point.clone());
                    visited.insert(instruction.clone());
                    updated = true;
                }
                Instruction::From(f) => {
                    add_edge(&mut adjacencies, &f.from, &f.key, &f.offset);
                    if let Some(p) = points.get(&f.from).cloned() {
                        solve_group(&mut points, &adjacencies, &f.key, p.offset(&f.offset));
                    }
                    if let Some(p) = points.get(&f.key).cloned() {
                        solve_group(
                            &mut points,
                            &adjacencies,
                            &f.from,
                            p.offset(&f.offset.scaled(-1)),
                        );
                    }
                    visited.insert(instruction.clone());
                    updated = true;
                }
                Instruction::Between(between) => {
                    // A ----- key ----- B
                    // key is between A and B.
                    // A is offset(key, B) from key.
                    // B is offset(key, A) from key.

                    relations.entry(between.key.clone()).or_default().push(
                        ThreeWayRelation::Between(BetweenRelation {
                            key: between.key.clone(),
                            a: between.a.clone(),
                            b: between.b.clone(),
                        }),
                    );
                    relations.entry(between.a.clone()).or_default().push(
                        ThreeWayRelation::OffsetFrom(OffsetFromRelation {
                            key: between.a.clone(),
                            a: between.key.clone(),
                            b: between.b.clone(),
                        }),
                    );
                    relations.entry(between.b.clone()).or_default().push(
                        ThreeWayRelation::OffsetFrom(OffsetFromRelation {
                            key: between.b.clone(),
                            a: between.key.clone(),
                            b: between.a.clone(),
                        }),
                    );

                    visited.insert(instruction.clone());
                    updated = true
                }
            }
        }
        for (key, relation_group) in relations.iter() {
            for relation in relation_group {
                let [first, second] = relation.dependencies();
                let new_point = match (points.get(key), a_offset_b(&adjacencies, first, second)) {
                    (Some(key_point), Some(d)) if !points.contains_key(first) => match relation {
                        ThreeWayRelation::Between(b) => {
                            // The center-point is known, first (and second) are now solvable.
                            Some((second, key_point.offset(&d.halved())))
                        }
                        ThreeWayRelation::OffsetFrom(o) => {
                            // The key is a known endpoint, we can solve for first.
                            Some((first, key_point.offset(&d)))
                        }
                    },
                    (None, _) => relation.try_solve(&points).map(|p| (key.as_str(), p)),
                    _ => None,
                };
                if let Some((target, point)) = new_point {
                    solve_group(&mut points, &adjacencies, target, point);
                    updated = true;
                }
            }
        }
    }

    points
}

fn part_two(lines: &[&str]) -> Point2D {
    let instructions = parse_instructions(lines);
    let points = build_points(&instructions);
    points.get("X").unwrap().clone()
}
