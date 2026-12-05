//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::HashSet;
use std::fs;
use std::sync::mpsc::Sender;

#[derive(Debug, Hash, Eq, PartialEq, Clone)]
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
    process(&commands, &mut results, 0);
    let result: usize = results.iter().sum();
    Ok(format!("{result}"))
}

fn process(commands: &Vec<Operator>, results: &mut HashSet<usize>, val: usize) {
    if results.len() == 10000 {
        // all possible numbers matched
        return;
    }
    commands.iter().for_each(|c| {
        let val = c.process(val);
        if val < 10000 {
            if results.get(&val).is_some() {
                // already somebody processing it, no need to check it
                return;
            }
            results.insert(val);
            process(commands, results, val);
        }
    });
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
