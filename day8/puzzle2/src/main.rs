//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::VecDeque;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let lines: Vec<&str> = input.lines().collect();

    let mut seed: Vec<char> = lines[0].split(": ").last().unwrap().chars().collect();

    let start: usize = lines[1].split(": ").last().unwrap().parse().unwrap();
    let len: usize = lines[2].split(": ").last().unwrap().parse().unwrap();

    let offset = 100000000000000;

    seed.push(seed[0]); // step 1
    seed.push(seed[2]); // step 2
    seed.push(seed[1]); // step 2

    let mut seed_len = seed.len();

    let mut target_seed_len = seed.len();
    let mut steps = 0;
    // determine how many chars we need in the look up
    while target_seed_len < offset + start + len {
        steps += 1;
        target_seed_len += steps;
    }

    let min_seed_len = steps * 2 - 1;

    let mut chunk: VecDeque<char> = VecDeque::new();
    chunk.push_front(seed[2]); // rolling chunk
    chunk.push_back(seed[1]); // rolling chunk

    let mut step = 2;

    loop {
        step += 1;

        chunk.pop_back(); // don't care about that
        chunk.push_front(seed[step * 2 - 3]);
        chunk.push_front(seed[step * 2 - 2]);

        if seed_len < min_seed_len {
            chunk.iter().for_each(|x| seed.push(*x));
        }

        seed_len += step;

        if seed_len >= offset + start + len {
            let skip = offset - (seed_len - step) + start - 1;

            let password: String = chunk.iter().skip(skip).take(len).collect();
            return Ok(password);
        }
    }
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
