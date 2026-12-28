use advent_of_code_2026::println_timed;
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
        println!("The answer to part one is [{},{}]", part_one.x, part_one.y)
    });

    println_timed(|| {
        let part_two = part_two(&lines);
        println!("The answer to part two is [{},{}]", part_two.x, part_two.y)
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

    fn as_float(&self) -> Point2DF {
        Point2DF {
            x: self.x as f64,
            y: self.y as f64,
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

// Part two: Gaussian Solver!

#[derive(Clone, PartialEq, Eq, Hash)]
struct AtInstruction {
    key: String,
    point: Point2D,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct FromInstruction {
    key: String,
    offset: Point2D,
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

#[derive(Clone)]
struct Point2DF {
    x: f64,
    y: f64,
}

fn to_i32(value: f64, epsilon: f64) -> Option<i32> {
    let rounded = value.round();
    if (value - rounded).abs() <= epsilon {
        Some(rounded as i32)
    } else {
        None
    }
}

impl Point2DF {
    fn scaled(&self, by: f64) -> Point2DF {
        Point2DF {
            x: self.x * by,
            y: self.y * by,
        }
    }

    fn subtracted(&self, other: &Point2DF) -> Point2DF {
        Point2DF {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    fn as_point(&self) -> Point2D {
        Point2D {
            x: to_i32(self.x, 1e-6).unwrap(),
            y: to_i32(self.y, 1e-6).unwrap(),
        }
    }
}

#[derive(Clone)]
struct Equation {
    coefficients: Vec<f64>,
    result: Point2DF,
}

impl Equation {
    fn new(schema: &[String], variables: &[(&String, i32)], result: Point2DF) -> Self {
        let mut coefficients = vec![0.; schema.len()];
        for (key, scale) in variables {
            let i = schema.binary_search(key).expect("Variable not in schema");
            coefficients[i] += *scale as f64;
        }
        Self {
            coefficients,
            result,
        }
    }

    fn scale(&mut self, by: f64) {
        for c in &mut self.coefficients {
            *c *= by;
        }
        self.result = self.result.scaled(by);
    }

    fn scaled(&self, by: f64) -> Equation {
        let mut other = self.clone();
        other.scale(by);
        other
    }

    fn subtract(&mut self, other: Equation) {
        for (c, other_c) in self.coefficients.iter_mut().zip(other.coefficients) {
            *c -= other_c
        }
        self.result = self.result.subtracted(&other.result);
    }
}

impl Instruction {
    fn key(&self) -> &str {
        match self {
            Instruction::At(a) => &a.key,
            Instruction::From(f) => &f.key,
            Instruction::Between(b) => &b.key,
        }
    }

    fn relations(&self) -> Vec<String> {
        match self {
            Instruction::At(_) => vec![],
            Instruction::From(f) => vec![f.from.to_string()],
            Instruction::Between(b) => vec![b.a.to_string(), b.b.to_string()],
        }
    }

    fn to_equation(&self, schema: &Vec<String>) -> Equation {
        match self {
            // "A is at (10, 30)".
            // (1)A + (0)B + (0)C + ... + (0)N = (10, 30)
            Instruction::At(a) => Equation::new(&schema, &[(&a.key, 1)], a.point.as_float()),
            // "A is (2, 3) from B."
            // A = B + (2, 3)
            // (1)A + (-1)B + (0)C + ... + 0(N) = (2, 3)
            Instruction::From(f) => {
                Equation::new(&schema, &[(&f.key, 1), (&f.from, -1)], f.offset.as_float())
            }
            // "C is between A and B."
            // (A + B) / 2 = C
            // 2C = A + B
            // (1)A + (1)B + (-2)C = (0, 0)
            Instruction::Between(b) => Equation::new(
                &schema,
                &[(&b.a, 1), (&b.b, 1), (&b.key, -2)],
                Point2DF { x: 0., y: 0. },
            ),
        }
    }
}

struct System {
    equations: Vec<Equation>,
    schema: Vec<String>,
}

impl System {
    fn from_instructions(instructions: &[Instruction]) -> Self {
        // The variables (coefficients) are defined by the sorted, unique instructions.
        let mut schema: Vec<String> = instructions
            .iter()
            .flat_map(|instruction| {
                let mut result = Vec::from([instruction.key().to_string()]);
                result.extend(instruction.relations());
                result
            })
            .collect();

        schema.sort();
        schema.dedup();

        // Each instruction is added as an equation to the system.
        Self {
            equations: instructions
                .iter()
                .map(|i| i.to_equation(&schema))
                .collect(),
            schema,
        }
    }

    fn value_at(&self, i: usize, j: usize) -> f64 {
        self.equations[i].coefficients[j]
    }
}

/// Returns the item at the index as a mutable reference, along with the rest of the mutable span.
fn extract_at_mut(
    span: &mut [Equation],
    idx: usize,
) -> (&mut Equation, impl Iterator<Item = &mut Equation>) {
    let (above, rest) = span.split_at_mut(idx);
    let (e, below) = rest.split_first_mut().unwrap();
    (e, above.iter_mut().chain(below))
}

/// Solves for every variable that has a unique value. Ignores unsolved variables and returns None
/// if the system can't be solved with the information given.
fn try_solve(mut system: System) -> Option<HashMap<String, Point2DF>> {
    let pivot_epsilon = 1e-9;
    let result_epsilon = 1e-6;
    let n = system.schema.len();
    let mut pivots: Vec<usize> = Vec::new(); // the pivot column of each finished row

    for col in 0..n {
        let row = pivots.len();
        let Some(best) = system
            .equations
            .iter()
            .enumerate()
            .skip(row)
            .max_by(|(_, a), (_, b)| {
                a.coefficients[col]
                    .abs()
                    .total_cmp(&b.coefficients[col].abs())
            })
            .map(|(idx, _)| idx)
        else {
            break; // every row already has a pivot
        };

        if system.value_at(best, col).abs() < pivot_epsilon {
            continue; // free variable: the column (variable) is unsolved.
        }

        system.equations.swap(row, best);

        // Normalize the pivot row.
        let (pivot_eq, other_eqs) = extract_at_mut(&mut system.equations, row);
        let inverse = 1.0 / pivot_eq.coefficients[col];
        pivot_eq.scale(inverse);

        // Subtract scale * pivot_row from each other row, to make this column 0 in each.
        for other_eq in other_eqs {
            let scale = other_eq.coefficients[col];
            if scale == 0. {
                continue;
            }
            other_eq.subtract(pivot_eq.scaled(scale));
            other_eq.coefficients[col] = 0.;
        }

        pivots.push(col);
    }

    // Rows without a pivot are now "0 = result".
    for eq in &system.equations[pivots.len()..] {
        if eq.result.x.abs() > result_epsilon || eq.result.y.abs() > result_epsilon {
            return None;
        }
    }

    // A variable is determined if all other variables are zero.
    let mut solved = HashMap::new();
    for (eq, &col) in system.equations.iter().zip(&pivots) {
        let is_determined = eq
            .coefficients
            .iter()
            .enumerate()
            .all(|(j, c)| j == col || c.abs() < pivot_epsilon);
        if is_determined {
            solved.insert(system.schema[col].clone(), eq.result.clone());
        }
    }
    Some(solved)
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
            offset: Point2D::from_string(offset),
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

/// Builds an adjacency list from the instructions.
fn get_adjacent_instructions(instructions: &Vec<Instruction>) -> HashMap<String, Vec<String>> {
    let mut adjacencies: HashMap<String, Vec<String>> = HashMap::with_capacity(instructions.len());
    for instruction in instructions {
        let mut variables = instruction.relations();
        variables.push(instruction.key().to_string());

        for a in &variables {
            let entry = adjacencies.entry(a.clone()).or_default();
            for b in &variables {
                if a != b && !entry.contains(b) {
                    entry.push(b.clone());
                }
            }
        }
    }
    adjacencies
}

/// Walks the adjacency list to find all instructions related to the starting key.
fn get_all_relatives(adjacencies: &HashMap<String, Vec<String>>, key: &str) -> HashSet<String> {
    let mut relatives = HashSet::default();
    let mut queue: VecDeque<String> = VecDeque::from([key.to_string()]);

    while !queue.is_empty() {
        let next = queue.pop_front().unwrap();
        if !relatives.contains(&next) {
            if let Some(neighbors) = adjacencies.get(&next) {
                queue.extend(neighbors.clone());
            }
            relatives.insert(next);
        }
    }
    relatives
}

/// Constructs an adjacency list from the instructions, then finds all variables related to the key.
fn get_relevant_instructions(instructions: Vec<Instruction>, key: &str) -> Vec<Instruction> {
    let adjacent_instructions = get_adjacent_instructions(&instructions);
    let related = get_all_relatives(&adjacent_instructions, key);
    instructions
        .into_iter()
        .filter(|instruction| {
            related.contains(instruction.key())
                || instruction
                    .relations()
                    .iter()
                    .any(|neighbor| related.contains(neighbor))
        })
        .collect()
}

fn part_two(lines: &[&str]) -> Point2D {
    let instructions = parse_instructions(lines);
    let relevant_instructions = get_relevant_instructions(instructions, "X");
    let system = System::from_instructions(&relevant_instructions);
    let solved = try_solve(system).expect("The equations contradict each other");

    solved.get("X").expect("X is not determined").as_point()
}
