use advent_of_code_2026::println_timed;
use std::cell::OnceCell;
use std::collections::HashMap;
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

#[derive(Clone, PartialEq)]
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
}

#[derive(Clone, PartialEq)]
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

    fn measure_offset(&self, other: Point2D) -> Offset2D {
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
                    .measure_offset(self.offset_to.evaluate());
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
//                  anymore. They are clustered into related groups or chains of instructions.
//                  Maybe a better approach to guarantee an exhaustive search of the "group"
//                  that SHOVEL belongs to is to first build an adjacency list, and traverse it to
//                  build up all of the input instructions we might need. If we only rely on adding
//                  related facts as we go, we might miss connections for already-visited keys that
//                  arise from the late-added expressions.

#[derive(Clone, PartialEq)]
struct AtInputs {
    key: String,
    at: Point2D,
}

#[derive(Clone, PartialEq)]
struct FromInputs {
    key: String,
    offset: Offset2D,
    from: String,
}

#[derive(Clone, PartialEq)]
struct ComputedFromInputs {
    key: String,
    offset_from: String,
    offset_to: String,
    from: String,
}

#[derive(Clone, PartialEq)]
struct BetweenInputs {
    key: String,
    a: String,
    b: String,
}

#[derive(Clone, PartialEq)]
enum ExpressionInputs {
    At(AtInputs),
    From(FromInputs),
    ComputedFrom(ComputedFromInputs),
    Between(BetweenInputs),
}

// A ----- X ----- B
// X is between A and B.
// A is distance(X, B) from X.
// B is distance(X, A) from X.

impl ExpressionInputs {
    fn get_implied_inputs(&self) -> Vec<ExpressionInputs> {
        match self {
            ExpressionInputs::At(a) => vec![],
            ExpressionInputs::From(f) => vec![ExpressionInputs::From(FromInputs {
                key: f.from.clone(),
                offset: f.offset.scaled(-1),
                from: f.key.clone(),
            })],
            ExpressionInputs::ComputedFrom(f) => vec![],
            ExpressionInputs::Between(betweenInputs) => vec![
                ExpressionInputs::ComputedFrom(ComputedFromInputs {
                    key: betweenInputs.a.clone(),
                    offset_from: betweenInputs.key.clone(),
                    offset_to: betweenInputs.b.clone(),
                    from: betweenInputs.key.clone()
                }),
                ExpressionInputs::ComputedFrom(ComputedFromInputs {
                    key: betweenInputs.b.clone(),
                    offset_from: betweenInputs.key.clone(),
                    offset_to: betweenInputs.a.clone(),
                    from: betweenInputs.key.clone()
                })
            ],
        }
    }

    fn key(&self) -> &str {
        match self {
            ExpressionInputs::At(a) => &a.key,
            ExpressionInputs::From(f) => &f.key,
            ExpressionInputs::ComputedFrom(f) => &f.key,
            ExpressionInputs::Between(b) => &b.key,
        }
    }
}

fn parse_instruction(instruction: &str) -> ExpressionInputs {
    let (key, expression) = split_once_or_panic(instruction, " is ");
    if expression.contains("at") {
        let (_, point) = split_once_or_panic(expression, "at ");
        ExpressionInputs::At(AtInputs {
            key: key.to_string(),
            at: Point2D::from_string(point),
        })
    } else if expression.contains("from") {
        let (offset, from) = split_once_or_panic(expression, " from ");
        ExpressionInputs::From(FromInputs {
            key: key.to_string(),
            offset: Offset2D::from_string(offset),
            from: from.to_string(),
        })
    } else if expression.contains("between") {
        let (_, between_expression) = split_once_or_panic(expression, "between ");
        let (a, b) = split_once_or_panic(between_expression, " and ");
        ExpressionInputs::Between(BetweenInputs {
            key: key.to_string(),
            a: a.to_string(),
            b: b.to_string(),
        })
    } else {
        panic!("Unexpected expression: {expression}")
    }
}

fn parse_instructions(lines: &[&str]) -> HashMap<String, Vec<ExpressionInputs>> {
    let mut result: HashMap<String, Vec<ExpressionInputs>> = HashMap::new();
    for line in lines {
        let parsed = parse_instruction(line);
        for implied in parsed.get_implied_inputs() {
            result.entry(implied.key().to_string()).or_default().push(implied);
        }
        result.entry(parsed.key().to_string()).or_default().push(parsed);
    }
    result
}

fn parse_expression_tree_uncached(
    raw_instructions: &HashMap<String, Vec<ExpressionInputs>>,
    key: &str,
    path: Vec<ExpressionInputs>,
) -> Option<Rc<dyn Expression>> {
    let resolved: Vec<Rc<dyn Expression>> = raw_instructions
        .get(key)
        .into_iter()
        .flatten()
        .filter(|instruction| !path.contains(instruction))
        .map(|instruction| -> Option<Rc<dyn Expression>> {
            let new_path = [path.as_slice(), &[instruction.clone()]].concat();
            let expr: Rc<dyn Expression> = match instruction {
                ExpressionInputs::At(at) => Rc::new(At {
                    point: at.at.clone(),
                }),
                ExpressionInputs::From(from) => {
                    let dependency = parse_expression_tree_uncached(raw_instructions, &from.from, new_path)?;
                    Rc::new(From {
                        variable: dependency,
                        offset: from.offset.clone(),
                        cached: OnceCell::new(),
                    })
                }
                ExpressionInputs::ComputedFrom(computed_from) => {
                    let variable = parse_expression_tree_uncached(raw_instructions, &computed_from.from, new_path.clone())?;
                    let offset_from = parse_expression_tree_uncached(raw_instructions, &computed_from.offset_from, new_path.clone())?;
                    let offset_to = parse_expression_tree_uncached(raw_instructions, &computed_from.offset_to, new_path)?;
                    Rc::new(FromComputed {
                        variable,
                        offset_from,
                        offset_to,
                        cached: OnceCell::new(),
                    })
                }
                ExpressionInputs::Between(between) => {
                    let a = parse_expression_tree_uncached(raw_instructions, &between.a, new_path.clone())?;
                    let b = parse_expression_tree_uncached(raw_instructions, &between.b, new_path)?;
                    Rc::new(Between {
                        a,
                        b,
                        cached: OnceCell::new(),
                    })
                }
            };
            Some(expr)
        })
        .flatten()
        .collect();

    if resolved.len() > 0 {
        Some(resolved[0].clone())
    } else {
        None
    }
}

fn part_two(lines: &[&str]) -> Point2D {
    let instructions = parse_instructions(lines);
    let x = parse_expression_tree_uncached(&instructions, "X", Vec::new());
    x.unwrap().evaluate()
}
