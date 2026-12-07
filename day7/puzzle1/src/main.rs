//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::VecDeque;
use std::collections::HashMap;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let mut instructions: VecDeque<Instruction> = VecDeque::new();

    for (line_nr, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if line.contains(" is at ") {
            let mut l = line.split(" is at ");
            let name = l.next().unwrap();
            let location: Vec<isize> = l
                .next()
                .unwrap()
                .split(",")
                .map(|x| x.parse().unwrap())
                .collect();

            let instruction = Instruction::new(
                line_nr,
                name.to_string(),
                Some(location[0]),
                Some(location[1]),
                InstructionMode::Location,
            );
            instructions.push_back(instruction);
        } else if line.contains(" is between ") {
            let mut l = line.split(" is between ");
            let name = l.next().unwrap();
            let location: Vec<String> = l
                .next()
                .unwrap()
                .split(" and ")
                .map(|x| x.to_string())
                .collect();

            let instruction = Instruction::new(
                line_nr,
                name.to_string(),
                None,
                None,
                InstructionMode::Between(location[0].clone(), location[1].clone()),
            );
            instructions.push_back(instruction);
        } else {
            let mut l = line.split(" is ");
            let name = l.next().unwrap().to_string();
            let mut location = l.next().unwrap().split(" from ");
            let delta: Vec<isize> = location
                .next()
                .unwrap()
                .split(",")
                .map(|x| x.parse().unwrap())
                .collect();
            let other = location.next().unwrap().to_string();
            let instruction = Instruction::new(
                line_nr,
                name.to_string(),
                None,
                None,
                InstructionMode::From(other, delta[0], delta[1]),
            );
            instructions.push_back(instruction);
        }
    }

    let mut queue: VecDeque<&Instruction> = VecDeque::new();

    let mut load_queue: VecDeque<&Instruction> = VecDeque::new();

    let find = "SHOVEL";

    let start = instructions.iter().find(|x| x.name == find).unwrap();

    queue.push_front(start);
    load_queue.push_back(start);

    while let Some(instruction) = queue.pop_back() {
        match &instruction.mode {
            InstructionMode::From(other, _dx, _dy) => {
                let next = instructions
                    .iter()
                    .find(|next| next.name == *other)
                    .unwrap();
                if !load_queue.contains(&next) {
                    queue.push_front(next);
                    load_queue.push_front(next);
                }
            }
            InstructionMode::Between(a, b) => {
                instructions
                    .iter()
                    .filter(|next| next.name == *a || next.name == *b)
                    .for_each(|next| {
                        if !load_queue.contains(&next) {
                            queue.push_front(next);
                            load_queue.push_front(next);
                        }
                    });
            }
            InstructionMode::Location => {}
            InstructionMode::None => {}
        }
    }

    let mut results:HashMap<String, (isize, isize)> = HashMap::new();

    // now for valid load quee, just pop and apply

    while let Some(instruction) = load_queue.pop_front() {
        let mut x: Option<isize> = None;
        let mut y: Option<isize> = None;
        match &instruction.mode {
            InstructionMode::From(other, dx, dy) => {
                let other = results.get(other).unwrap();
                x = Some(other.0 + dx);
                y = Some(other.1 + dy);
            }
            InstructionMode::Between(a, b) => {

                let a = results.get(a).unwrap();
                let b = results.get(b).unwrap();

                x = Some((a.0 + b.0) / 2);
                y = Some((a.1+ b.1) / 2);
            }
            InstructionMode::Location => {
                x = instruction.x;
                y = instruction.y;
            }
            InstructionMode::None => {}
        }
        if let Some(x) = x && let Some(y) = y {
            results.insert(instruction.name.clone(), (x,y));
        }
    }

    let (_key, showel) = results.iter().find(|(key, _val)| *key == find).unwrap();

    Ok(format!("{},{}", showel.0, showel.1))
}

fn main() {
    aoc::main(solver, None)
}

#[derive(Debug, PartialEq, Eq, Ord, PartialOrd)]
pub enum InstructionMode {
    Location,
    From(String, isize, isize),
    Between(String, String),
    None,
}

#[derive(Debug, PartialEq, Eq, Ord, PartialOrd)]
pub struct Instruction {
    pub id: usize,
    pub name: String,
    pub x: Option<isize>,
    pub y: Option<isize>,
    pub mode: InstructionMode,
}

impl Instruction {
    pub fn new(
        id: usize,
        name: String,
        x: Option<isize>,
        y: Option<isize>,
        mode: InstructionMode,
    ) -> Instruction {
        Instruction {
            id,
            name,
            x,
            y,
            mode,
        }
    }
}

#[cfg(test)]
mod test;
