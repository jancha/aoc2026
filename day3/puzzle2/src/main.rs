//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let mut field: [[char; 141]; 141] = [['.'; 141]; 141];
    let lines = input.lines();
    let mut field_dim: isize = 0;
    for (y, line) in lines.enumerate() {
        let line = line.trim();
        if field_dim == 0 {
            field_dim = line.len() as isize;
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
            let c = field[y as usize][x as usize];
            if c == '#' {
                let x_max = field_dim - x;
                let y_max = field_dim - y;
                for dx in 1..x_max {
                    for dy in 0..y_max {
                        let x1 = x + dx;
                        let y1 = y + dy;
                        let x2 = x1 - dy;
                        let y2 = y1 + dx;
                        let x3 = x - dy;
                        let y3 = y + dx;

                        if x1 >= 0
                            && x2 >= 0
                            && x3 >= 0
                            && y1 >= 0
                            && y2 >= 0
                            && y3 >= 0
                            && y1 < field_dim
                            && y2 < field_dim
                            && y3 < field_dim
                            && x1 < field_dim
                            && x2 < field_dim
                            && x3 < field_dim
                            && field[y1 as usize][x1 as usize] == '#'
                            && field[y2 as usize][x2 as usize] == '#'
                            && field[y3 as usize][x3 as usize] == '#'
                        {
                            squares += 1;
                        }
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
