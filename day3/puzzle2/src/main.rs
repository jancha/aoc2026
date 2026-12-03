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
                let x_max = field_dim - x;
                let y_max = field_dim - y;
                for p in 1..x_max {
                    // end of horizontal space
                    for offset in 1..y_max {
                        // try all lenghts
                        let x1 = (x + p) as isize;
                        let y1 = (y + offset) as isize;
                        let dx = x1 - x as isize;
                        let dy = y1 - y as isize;
                        let x2 = x1 - dy;
                        let y2 = y1 + dx;
                        let x3 = x as isize - dy;
                        let y3 = y as isize + dx;

                        if x1 >= 0 && x2 >= 0 && x3 >= 0 && y1 >= 0 && y2 >= 0 && y3 >= 0 {
                            let x1 = x1 as usize;
                            let y1 = y1 as usize;
                            let x2 = x2 as usize;
                            let y2 = y2 as usize;
                            let x3 = x3 as usize;
                            let y3 = y3 as usize;
                            if y1 < field_dim
                                && y2 < field_dim
                                && y3 < field_dim
                                && x1 < field_dim
                                && x2 < field_dim
                                && x3 < field_dim
                                && field[y1][x1] == '#'
                                && field[y2][x2] == '#'
                                && field[y3][x3] == '#'
                            {
                                squares += 1;
                            }
                        }
                    }
                }
                // manage rotations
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
