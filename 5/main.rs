use advent_of_code_2026::println_timed;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fmt;
use std::fs;

pub fn main() {
    let path = "../inputs/5/input.txt";

    println_timed(|| {
        let part_one = part_one(path);
        print!("Part one: {part_one}");
    });

    println_timed(|| {
        let part_two = part_two(path);
        print!("Part two: {part_two}");
    });
}

// Plan (part one): This looks like a graph problem, where the root is the value 0, and the
//                  "edges" leading out of that state are button presses that transform the value.
//                  The graph is depth limited; the problem provides a fixed depth of three.
//                  So we just have to model the edges by implementing the various rules and visit
//                  every branch.

trait Button: ButtonClone + fmt::Debug {
    fn is_pressable(&self, chain: &ButtonChain) -> bool;
    fn evaluate(&self, x: i32) -> i32;
    fn from_str(input: &str) -> Self
    where
        Self: Sized;
}

trait ButtonClone {
    fn clone_box(&self) -> Box<dyn Button>;
}

impl<T: Button + Clone + 'static> ButtonClone for T {
    fn clone_box(&self) -> Box<dyn Button> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn Button> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

#[derive(Clone, Debug)]
struct ButtonAndValue {
    button: Box<dyn Button>,
    value: i32,
}

#[derive(Clone, Debug, Default)]
struct ButtonChain {
    buttons: Vec<ButtonAndValue>,
}

impl ButtonChain {
    fn evaluate(&self) -> i32 {
        self.buttons.last().map_or(0, |bv| bv.value)
    }
}

#[derive(Clone)]
struct Append {
    value: i32,
}

impl fmt::Debug for Append {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.value)
    }
}

impl Button for Append {
    fn is_pressable(&self, _chain: &ButtonChain) -> bool {
        true
    }
    fn evaluate(&self, input: i32) -> i32 {
        input * 10 + self.value
    }
    fn from_str(input: &str) -> Append {
        let digit = input
            .chars()
            .next()
            .and_then(|c| c.to_digit(10))
            .expect("Append expects a single digit");
        Append {
            value: digit as i32,
        }
    }
}

#[derive(Clone)]
struct Multiply {
    by: i32,
}

impl fmt::Debug for Multiply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[*{}]", self.by)
    }
}

impl Button for Multiply {
    fn is_pressable(&self, chain: &ButtonChain) -> bool {
        chain.buttons.len() > 0
    }
    fn evaluate(&self, input: i32) -> i32 {
        input * self.by
    }
    fn from_str(input: &str) -> Multiply {
        let by = input
            .strip_prefix('*')
            .and_then(|rest| rest.parse().ok())
            .expect("Multiply expects '*' followed by a number");
        Multiply { by }
    }
}

#[derive(Clone)]
struct Divide {
    by: i32,
}

impl fmt::Debug for Divide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[/{}]", self.by)
    }
}

impl Button for Divide {
    fn is_pressable(&self, chain: &ButtonChain) -> bool {
        chain.buttons.len() > 0
    }
    fn evaluate(&self, input: i32) -> i32 {
        input / self.by
    }
    fn from_str(input: &str) -> Divide {
        let by = input
            .strip_prefix('/')
            .and_then(|rest| rest.parse().ok())
            .expect("Divide expects '/' followed by a number");
        Divide { by }
    }
}

#[derive(Clone)]
struct Replace {
    old: i32,
    new: i32,
}

impl fmt::Debug for Replace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}->{}]", self.old, self.new)
    }
}

impl Button for Replace {
    fn is_pressable(&self, chain: &ButtonChain) -> bool {
        // The replace button appears to only be pressable if it's not a no-op.
        let result = chain.evaluate();
        result != self.evaluate(result)
    }
    fn evaluate(&self, input: i32) -> i32 {
        let as_str = input.to_string();
        let replaced_str = as_str.replace(&self.old.to_string(), &self.new.to_string());
        replaced_str
            .parse::<i32>()
            .unwrap_or_else(|err| panic!("Replace: failed to parse: {err}"))
    }
    fn from_str(input: &str) -> Replace {
        let (old, new) = input
            .split_once("->")
            .expect("Replace expects the form 'old->new'");
        Replace {
            old: old.parse().expect("invalid number before '->'"),
            new: new.parse().expect("invalid number after '->'"),
        }
    }
}

#[derive(Clone)]
struct ToOctal {}

impl fmt::Debug for ToOctal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[oct]")
    }
}

impl Button for ToOctal {
    fn is_pressable(&self, _chain: &ButtonChain) -> bool {
        true
    }
    fn evaluate(&self, input: i32) -> i32 {
        let as_octal = format!("{input:o}");
        as_octal
            .parse::<i32>()
            .unwrap_or_else(|err| panic!("Octal: failed to parse: {err}"))
    }
    fn from_str(_input: &str) -> ToOctal {
        ToOctal {}
    }
}

#[derive(Clone)]
struct Backspace {}

impl fmt::Debug for Backspace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[bksp]")
    }
}

impl Button for Backspace {
    fn is_pressable(&self, chain: &ButtonChain) -> bool {
        chain.buttons.len() > 0
    }
    fn evaluate(&self, input: i32) -> i32 {
        let as_str = input.to_string();
        if as_str.len() == 1 {
            return 0;
        }
        let mut chars = as_str.chars();
        chars.next_back();
        chars
            .as_str()
            .parse::<i32>()
            .unwrap_or_else(|err| panic!("Backspace: failed to parse : {err}"))
    }
    fn from_str(_input: &str) -> Backspace {
        Backspace {}
    }
}

fn strip_ends(input: &str) -> &str {
    let mut chars = input.chars();
    chars.next();
    chars.next_back();
    chars.as_str()
}

fn parse_button(input: &str) -> Box<dyn Button> {
    let raw = strip_ends(input);
    if raw.len() == 1 {
        return Box::new(Append::from_str(&raw));
    } else if raw.starts_with('*') {
        return Box::new(Multiply::from_str(&raw));
    } else if raw.starts_with('/') {
        return Box::new(Divide::from_str(&raw));
    } else if raw.starts_with(|c: char| c.is_ascii_digit()) {
        return Box::new(Replace::from_str(&raw));
    } else if raw == "oct" {
        return Box::new(ToOctal::from_str(&raw));
    } else if raw == "bksp" {
        return Box::new(Backspace::from_str(&raw));
    }
    panic!("Unsupported button: [{raw}]")
}

fn parse_buttons(contents: &str) -> Vec<Box<dyn Button>> {
    contents
        .split(' ')
        .map(|as_string| parse_button(as_string))
        .collect()
}

fn build_button_chains(
    results: &mut Vec<ButtonChain>,
    buttons: &Vec<Box<dyn Button>>,
    max_depth: usize,
    current_depth: usize,
) {
    if current_depth == max_depth {
        return;
    }
    if current_depth == 1 {
        // Special case; no button presses.
        results.push(ButtonChain {
            buttons: Vec::default(),
        });
        // Initial button presses.
        results.extend(
            buttons
                .iter()
                .filter(|button| button.is_pressable(&ButtonChain::default()))
                .map(|button| ButtonChain {
                    buttons: vec![ButtonAndValue {
                        button: button.clone(),
                        value: button.evaluate(0),
                    }],
                }),
        );
    }
    let next_layer: Vec<ButtonChain> = results
        .iter()
        .filter(|chain| chain.buttons.len() == current_depth)
        .flat_map(|chain| {
            buttons
                .iter()
                .filter(|button| button.is_pressable(chain))
                .map(move |button| {
                    let mut new_chain = chain.clone();
                    new_chain.buttons.push(ButtonAndValue {
                        button: button.clone(),
                        value: button.evaluate(chain.evaluate()),
                    });
                    new_chain
                })
        })
        .collect();
    results.extend(next_layer);

    build_button_chains(results, &buttons, max_depth, current_depth + 1);
}

fn part_one(path: &str) -> i32 {
    let contents = fs::read_to_string(path).expect("Failed to read input file.");
    let buttons = parse_buttons(contents.trim());

    let mut results: Vec<ButtonChain> = Vec::default();
    build_button_chains(&mut results, &buttons, 3, 1);

    let unique_results: HashSet<i32> = results
        .into_iter()
        .map(|button_chain| button_chain.evaluate())
        .collect();

    unique_results.iter().sum()
}

// Plan (part two): The tricky part here seems to be knowing when to terminate, now that we're no
//                  longer depth-limited. This looks like a BFS - just keep searching until for
//                  every button chain, there are no buttons that would yield a valid value.
//                  But how do we know when to terminate? There are button chains that would loop
//                  endlessly, e.g. backspace append, backspace append...
//                  I think the way to avoid this is disqualifying new buttons that yield a result
//                  already seen in that button's chain.

fn digit_count(n: i32) -> u32 {
    let mut n = n.unsigned_abs();
    let mut count = 1;
    while n >= 10 {
        n /= 10;
        count += 1;
    }
    count
}

fn part_two(path: &str) -> i32 {
    let contents = fs::read_to_string(path).expect("Failed to read input file.");
    let buttons = parse_buttons(contents.trim());
    let mut seen: HashSet<i32> = HashSet::from([0]); // the empty display
    let mut queue: VecDeque<i32> = VecDeque::new();

    // First presses, from the empty display.
    let empty = ButtonChain::default();
    for button in buttons.iter().filter(|b| b.is_pressable(&empty)) {
        let value = button.evaluate(0);
        if digit_count(value) < 5 && seen.insert(value) {
            queue.push_back(value);
        }
    }

    // After the first press, only the current value matters.
    while let Some(value) = queue.pop_front() {
        // is_pressable wants a chain, so make a one-press chain holding `value`.
        let chain = ButtonChain {
            buttons: vec![ButtonAndValue {
                button: buttons[0].clone(),
                value,
            }],
        };
        for button in buttons.iter().filter(|b| b.is_pressable(&chain)) {
            let next = button.evaluate(value);
            if digit_count(next) < 5 && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }

    seen.iter().sum()
}
