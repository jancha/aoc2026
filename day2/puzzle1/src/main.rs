//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::BTreeMap;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let mut waypoints: BTreeMap<char, usize> = BTreeMap::new();
    for (i, c) in "roygbv".char_indices() {
        waypoints.insert(c, i);
    }
    let mut position = 0;
    let mut distance = 0;
    for i in input.trim().chars() {
        let next = *(waypoints.get(&i).unwrap());
        let d = if next < position {
            6 - position + next
        } else if next == position {
            6
        } else {
            next - position
        };
        distance += d;
        position = next;
    }
    Ok(format!("{distance}"))
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
