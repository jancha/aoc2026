//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let mut instructions = 0;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let len = line.len();
        let line: Vec<char> = line.chars().collect();
        for i in 1..=len {
            if fit(i, &line) {
                instructions += i;
                break;
            }
        }
    }
    Ok(format!("{instructions}"))
}
fn fit(len: usize, line: &[char]) -> bool {
    let mut chars_at: [char; 25] = ['?'; 25]; // with some reserve
    let mut steps = line.len() / len;
    if steps * len < line.len() {
        steps += 1;
    }
    for i in 0..steps {
        for (j, c) in chars_at.iter_mut().enumerate().take(len) {
            if let Some(char) = line.get(len * i + j) && *char != '?' {
                if *c == '?' {
                    *c = *char;
                } else {
                    if *c != *char {
                        return false;
                    }
                }
            }
        }
    }
    true
}
fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
