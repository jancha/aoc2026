use aoc::AOCError;
//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::BTreeMap;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;

    let mut instructions: BinaryHeap<Instruction> = BinaryHeap::new();

    for (line_nr, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if line.contains(" is at ") {
            let mut l = line.split(" is at ");
            let name = l.next().unwrap();
            let location: Vec<isize> = l
                .next()
                .unwrap()
                .split(",")
                .map(|x| x.parse().unwrap())
                .collect();

            let instruction = Instruction::new(
                line_nr,
                name.to_string(),
                Some(location[0]),
                Some(location[1]),
                InstructionMode::Location,
            );
            instructions.push(instruction);
        } else if line.contains(" is between ") {
            let mut l = line.split(" is between ");
            let name = l.next().unwrap();
            let location: Vec<String> = l
                .next()
                .unwrap()
                .split(" and ")
                .map(|x| x.to_string())
                .collect();

            let instruction = Instruction::new(
                line_nr,
                name.to_string(),
                None,
                None,
                InstructionMode::Between(location[0].clone(), location[1].clone()),
            );
            instructions.push(instruction);
        } else {
            let mut l = line.split(" is ");
            let name = l.next().unwrap().to_string();
            let mut location = l.next().unwrap().split(" from ");
            let delta: Vec<isize> = location
                .next()
                .unwrap()
                .split(",")
                .map(|x| x.parse().unwrap())
                .collect();
            let other = location.next().unwrap().to_string();
            let instruction = Instruction::new(
                line_nr,
                name.to_string(),
                None,
                None,
                InstructionMode::From(other, delta[0], delta[1]),
            );
            instructions.push(instruction);
        }
    }

    let subset = find_subset(&instructions, "HF");

    // build constraint matrix first\

    let (mut matrix, variables) = build_matrix(subset);

    // use gaugasian elimination

    if let Some(result) = gaugasian_elimanation(
        &mut matrix,
        variables.iter().position(|x| x == "X").unwrap(),
    ) {
        Ok(format!("{},{}", result.0, result.1))
    } else {
        Err(Box::new(AOCError::String(
            "Could not find solution".to_string(),
        )))
    }
}

fn gaugasian_elimanation(matrix: &mut [Vec<f64>], var: usize) -> Option<(isize, isize)> {
    const EPS: f64 = 1e-9; // floating point rounding error

    let rows = matrix.len();
    let cols = matrix[0].len();

    let mut pivot_row = 0;

    for pivot_col in 2..cols {
        if pivot_row >= rows {
            break;
        }

        // determine best row, where pivot col value is the largest
        let mut best_row = pivot_row;

        matrix
            .iter()
            .enumerate()
            .skip(pivot_row)
            .for_each(|(row_id, row)| {
                if row[pivot_col].abs() > matrix[best_row][pivot_col].abs() {
                    best_row = row_id
                }
            });

        // no valid pivot exists. skip.

        if matrix[best_row][pivot_col].abs() < EPS {
            continue;
        }

        matrix.swap(pivot_row, best_row);

        let pivot = matrix[pivot_row][pivot_col]; //normlize, to bring to 1

        matrix[pivot_row].iter_mut().for_each(|x| *x /= pivot);

        let pivot_row_data = matrix[pivot_row].clone();
        // eliminate variable from other rows
        matrix
            .iter_mut()
            .enumerate()
            .filter(|(row_id, _row)| *row_id != pivot_row)
            .for_each(|(_row_id, row)| {
                let factor = row[pivot_col];
                if factor == 0. {
                    // skip nothing to eliminate
                    return;
                }
                row.iter_mut().enumerate().for_each(|(col_id, col)| {
                    *col -= pivot_row_data[col_id] * factor;
                });

                row[pivot_col] = 0.; //
            });

        pivot_row += 1;
    }

    if let Some(row) = matrix.iter().find(|row| {
        (row[var] - 1.).abs() < EPS
            && row
                .iter()
                .enumerate()
                .skip(2)
                .all(|(pos, val)| pos == var || val.abs() < EPS)
    }) {
        return Some((row[0].round() as isize, row[1].round() as isize));
    }

    None
}

fn build_matrix(instructions: Vec<&Instruction>) -> (Vec<Vec<f64>>, Vec<String>) {
    let mut matrix: Vec<Vec<f64>> = Vec::new();
    let mut variables: Vec<String> = Vec::new();

    variables.push("x".to_string());
    variables.push("y".to_string());

    for i in instructions {
        match &i.mode {
            InstructionMode::Location => {
                let var_pos = ensure_variable(&mut variables, &i.name);
                let mut row = build_row(variables.len());
                row[var_pos] = 1.;
                row[0] = i.x.unwrap() as f64;
                row[1] = i.y.unwrap() as f64;
                matrix.push(row);
            }
            InstructionMode::From(other, dx, dy) => {
                let var_pos = ensure_variable(&mut variables, &i.name);
                let var_pos_other = ensure_variable(&mut variables, other);

                let mut row = build_row(variables.len());

                row[var_pos] = 1.;
                row[var_pos_other] = -1.;
                row[0] = *dx as f64;
                row[1] = *dy as f64;
                matrix.push(row);
            }
            InstructionMode::Between(other_a, other_b) => {
                let var_pos = ensure_variable(&mut variables, &i.name);
                let var_pos_other_a = ensure_variable(&mut variables, other_a);
                let var_pos_other_b = ensure_variable(&mut variables, other_b);

                let mut row = build_row(variables.len());

                row[var_pos] += 2.;
                row[var_pos_other_a] -= 1.;
                row[var_pos_other_b] -= 1.;
                row[0] = 0.;
                row[1] = 0.;
                matrix.push(row);
            }
            InstructionMode::None => {}
        }
    }

    for row in &mut matrix {
        row.resize(variables.len(), 0.);
    }

    (matrix, variables)
}

fn build_row(len: usize) -> Vec<f64> {
    let row: Vec<f64> = vec![0.; len];
    row
}
fn ensure_variable(variables: &mut Vec<String>, var: &str) -> usize {
    if let Some(pos) = variables.iter().position(|v| v == var) {
        pos
    } else {
        variables.push(var.to_string());
        variables.len() - 1
    }
}

fn variables(instruction: &Instruction) -> impl Iterator<Item = &str> {
    let (a, b) = match &instruction.mode {
        InstructionMode::From(other, _, _) => (Some(other.as_str()), None),
        InstructionMode::Between(a, b) => (Some(a.as_str()), Some(b.as_str())),
        _ => (None, None),
    };
    [Some(instruction.name.as_str()), a, b]
        .into_iter()
        .flatten()
}

fn find_subset<'a>(instructions: &'a BinaryHeap<Instruction>, var: &str) -> Vec<&'a Instruction> {
    let rows: Vec<&Instruction> = instructions.iter().collect();

    // Variable -> all instructions containing it
    let mut index: HashMap<&str, Vec<usize>> = HashMap::new();

    for (i, instruction) in rows.iter().enumerate() {
        for name in variables(instruction) {
            index.entry(name).or_default().push(i);
        }
    }

    let mut visited_vars = HashSet::new();
    let mut visited_rows = HashSet::new();
    let mut queue = VecDeque::from([var]);
    let mut subset = Vec::new();

    while let Some(name) = queue.pop_front() {
        if !visited_vars.insert(name) {
            continue;
        }

        if let Some(indices) = index.get(name) {
            for &i in indices {
                if !visited_rows.insert(i) {
                    continue;
                }

                let instruction = rows[i];
                subset.push(instruction);

                queue.extend(variables(instruction));
            }
        }
    }

    subset
}

fn main() {
    aoc::main(solver, None);
}

#[derive(Debug, PartialEq, Eq, Ord, PartialOrd)]
pub enum InstructionMode {
    Location,
    From(String, isize, isize),
    Between(String, String),
    None,
}
#[derive(Debug, PartialEq, Eq, Ord, PartialOrd)]
pub struct Instruction {
    pub id: usize,
    pub name: String,
    pub x: Option<isize>,
    pub y: Option<isize>,
    pub mode: InstructionMode,
}

impl Instruction {
    pub fn new(
        id: usize,
        name: String,
        x: Option<isize>,
        y: Option<isize>,
        mode: InstructionMode,
    ) -> Instruction {
        Instruction {
            id,
            name,
            x,
            y,
            mode,
        }
    }
}

#[cfg(test)]
mod test;
