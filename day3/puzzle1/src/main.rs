//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;

    let mut field: [[char; 141]; 141] = [['.'; 141]; 141];

    let lines = input.lines();

    let mut field_dim = 0;

    for (y, line) in lines.enumerate() {
        let line = line.trim();
        if field_dim == 0 {
            field_dim = line.len();
        }
        if line.is_empty() {
            continue;
        }
        for (x, c) in line.char_indices() {
            field[y][x] = c;
        }
    }

    let mut squares = 0;
    for y in 0..field_dim - 1 {
        for x in 0..field_dim - 1 {
            let c = field[y][x];
            if c == '#' {
                let d = field_dim - x.max(y);

                for p in 1..d {
                    if field[y + p][x] == '#'
                        && field[y][x + p] == '#'
                        && field[y + p][x + p] == '#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    Ok(format!("{squares}"))
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
