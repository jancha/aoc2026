//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;
use std::sync::mpsc::Sender;

enum Operator<'a> {
    Add(usize),
    Multiply(usize),
    Divide(usize),
    Replace((&'a str, &'a str)),
    Oct(),
}

impl<'a> From<&'a str> for Operator<'a> {
    fn from(value: &'a str) -> Operator<'a> {
        let first_char = value.chars().next().unwrap();

        match first_char {
            '*' => {
                let n = value[1..].parse::<usize>().unwrap();
                Operator::Multiply(n)
            }
            '/' => {
                let n = value[1..].parse::<usize>().unwrap();
                Operator::Divide(n)
            }
            'o' => Operator::Oct(),
            _ => {
                if value.find("->").is_some() {
                    let n: Vec<&str> = value.split("->").collect();
                    Operator::Replace((n[0], n[1]))
                } else {
                    let n = value[0..].parse::<usize>().unwrap();
                    Operator::Add(n)
                }
            }
        }
    }
}

impl<'a> Operator<'a> {
    fn process(&self, val: usize) -> usize {
        match self {
            Operator::Add(v) => val * 10 + v,
            Operator::Multiply(v) => val * v,
            Operator::Divide(v) => val / v,
            Operator::Replace((from, to)) => {
                let v: usize = format!("{val}").replace(from, to).parse().unwrap();
                v
            }
            Operator::Oct() => {
                let o: usize = format!("{:o}", val).parse().unwrap();
                o
            }
        }
    }
}

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let input = input
        .replace("[", "")
        .replace("]", "")
        .replace("bksp", "/10");
    let commands: Vec<Operator> = input.trim().split(" ").map(|x| x.into()).collect();
    let mut results: HashSet<usize> = HashSet::new();
    let mut queue: VecDeque<usize> = VecDeque::new();

    queue.push_back(0);
    results.insert(0);

    while let Some(val) = queue.pop_front() {
        commands.iter().for_each(|c| {
            let new_val = c.process(val);
            if new_val < 10000 && results.insert(new_val) {
                queue.push_back(new_val);
            }
        });
    }

    let result: usize = results.iter().sum();
    Ok(format!("{result}"))
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
