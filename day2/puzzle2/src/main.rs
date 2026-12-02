//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::BTreeMap;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let input = input.trim();
    let mut waypoints: BTreeMap<char, usize> = BTreeMap::new();
    for (i, c) in "roygbv".char_indices() {
        waypoints.insert(c, i);
    }
    let mut program: BTreeMap<char, usize> = BTreeMap::new();
    let mut position = 0;
    let mut distance = 0;
    for i in input.chars() {
        *program.entry(i).or_default() += 1;
    }
    while !program.is_empty() {
        let mut max = 0;
        let mut max_c = '\0';
        let mut max_next = 0;
        for c in program.keys() {
            let (d, next) = distance_to(&waypoints, position, c);
            if d > max {
                max = d;
                max_c = *c;
                max_next = next;
            }
        }
        distance += max;
        position = max_next;
        program.entry(max_c).and_modify(|x| *x -= 1);
        if *program.get(&max_c).unwrap() == 0 {
            program.remove(&max_c);
        }
    }
    Ok(format!("{distance}"))
}

fn distance_to(waypoints: &BTreeMap<char, usize>, position: usize, color: &char) -> (usize, usize) {
    let next = *(waypoints.get(color).unwrap());

    let d = if next < position {
        6 - position + next
    } else if next == position {
        6
    } else {
        next - position
    };
    (d, next)
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
