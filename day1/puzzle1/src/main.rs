//use aoc::AOCError; use for error
use aoc::Message;
use aoc::Result;
use std::collections::BTreeMap;
use std::fs;
use std::sync::mpsc::Sender;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let mut ids: BTreeMap<usize, usize> = BTreeMap::new();
    for i in input.lines() {
        let i = i.trim();
        if i.is_empty() {
            continue;
        }
        let id: usize = i.parse().unwrap();
        ids.entry(id).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut ids_v: Vec<(&usize, &usize)> = ids.iter().collect();
    ids_v.sort_by_key(|x| x.1);
    ids_v.reverse();
    let r: usize = ids_v.iter().take(3).map(|x| x.0).product();
    Ok(format!("{r}"))
}

fn main() {
    aoc::main(solver, None)
}

#[cfg(test)]
mod test;
