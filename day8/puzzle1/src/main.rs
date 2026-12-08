//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let lines: Vec<&str> = input.lines().collect();

    let mut seed: Vec<char> = lines[0].split(": ").last().unwrap().chars().collect();
    let start: usize = lines[1].split(": ").last().unwrap().parse().unwrap();
    let len: usize = lines[2].split(": ").last().unwrap().parse().unwrap();

    let target = start + len;

    let mut step = 1;
    while seed.len() < target {
        let mut a: Vec<char> = Vec::new();
        seed.iter().skip(step - 1).take(step).rev().for_each(|c| {
            a.push(*c);
        });
        a.into_iter().for_each(|x| seed.push(x));
        step += 1;
    }

    let password: String = seed.iter().skip(start - 1).take(len).collect();

    Ok(password)
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
