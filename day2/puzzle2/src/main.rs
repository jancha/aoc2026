//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::BTreeMap;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    for i in input.lines() {
        let i = i.trim();
        if i.is_empty() {
            continue;
        }
        let id: usize = i.parse().unwrap();
    }
    Ok(format!("{r}"))
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
