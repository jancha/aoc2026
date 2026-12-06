use aoc::AOCError;
use aoc::Message;
use aoc::Result;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::fmt::Debug;
use std::fs;
use std::hash::{Hash, Hasher};
use std::rc::{Rc, Weak};
use std::sync::mpsc::Sender;

type NodeT = Rc<Node<usize>>;

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let mut nodes: BTreeMap<usize, NodeT> = BTreeMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let line: Vec<&str> = line.split("-").collect();

        let from = line[0].parse().unwrap();
        let to: Vec<usize> = line[1]
            .trim()
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();

        let from_node = if let Some(node) = nodes.get(&from) {
            (*node).clone()
        } else {
            let node = Rc::new(Node::new(from));
            nodes.insert(from, node);
            (*nodes.get(&from).unwrap()).clone()
        };

        for to in to {
            let to_node = if let Some(node) = nodes.get(&to) {
                node
            } else {
                let node = Rc::new(Node::new(to));
                nodes.insert(to, node);
                nodes.get(&to).unwrap()
            };
            from_node.push_to(to, Rc::downgrade(to_node), None);
            to_node.push_to(from, Rc::downgrade(&from_node), None);
        }
    }

    // find corners

    let mut corners: Vec<NodeT> = Vec::new();
    for n in nodes.values() {
        if n.to.borrow().len() == 2 {
            corners.push(n.clone());
        }
    }

    let mut min_cost = None;
    let mut max_cost = None;

    let mut diagonal_corner = 0;

    let mut paths: BTreeMap<usize, GraphSearchOutput<usize>> = BTreeMap::new();
    for i in 1..4 {
        let search_input = GraphSearchInput::new(&nodes, corners[0].name, corners[i].name);
        let search_output = bfs(search_input).unwrap();
        if let Some(cost) = search_output.cost {
            if min_cost.is_none() {
                min_cost = Some(cost);
                max_cost = Some(cost);
                diagonal_corner = i;
            } else {
                min_cost = Some(min_cost.unwrap().min(cost));
                if cost > max_cost.unwrap() {
                    diagonal_corner = i;
                    max_cost = Some(cost);
                }
            }
        }
        paths.insert(i, search_output);
    }

    let mut i = (1..4).filter(|x| *x != diagonal_corner);
    let s1 = i.next();
    let s2 = i.next();
    let s1 = s1.unwrap();
    let s2 = s2.unwrap();

    let mid1 = paths.get(&s1).unwrap();
    let mid1 = mid1.path[mid1.path.len() / 2];

    let search_input =
        GraphSearchInput::new(&nodes, corners[diagonal_corner].name, corners[s2].name);
    let search_output = bfs(search_input).unwrap();
    let mid2 = search_output.path[search_output.path.len() / 2];

    let search_input = GraphSearchInput::new(&nodes, mid1, mid2);
    let search_output = bfs(search_input).unwrap();

    let output = search_output.path[search_output.path.len() / 2];

    Ok(format!("{output}"))
}

fn main() {
    aoc::main(solver, None)
}

pub struct Node<T> {
    pub name: T,
    pub to: RefCell<Vec<Link<T>>>,
}

pub struct Link<T> {
    pub to_name: T,
    pub to: Weak<Node<T>>,
    pub cost: Option<usize>,
}

impl<T> Link<T> {
    pub fn new(to_name: T, to: Weak<Node<T>>, cost: Option<usize>) -> Link<T> {
        Link { to_name, to, cost }
    }
}

impl<T: Eq> Eq for Link<T> {}

impl<T: PartialEq> PartialEq<Link<T>> for Link<T> {
    fn eq(&self, other: &Link<T>) -> bool {
        Weak::upgrade(&self.to) == Weak::upgrade(&other.to)
    }
}

impl<T: Eq> Eq for Node<T> {}

impl<T: Hash> Hash for Node<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl<T: Clone + Debug> Debug for Node<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let to: Vec<_> = self
            .to
            .borrow()
            .iter()
            .map(|link| {
                let node = Weak::upgrade(&link.to).unwrap();
                (node.id(), link.cost)
            })
            .collect();

        f.debug_struct("Node")
            .field("name", &self.name)
            .field("to", &to)
            .finish()
    }
}

impl<T: PartialEq> PartialEq<Node<T>> for Node<T> {
    fn eq(&self, other: &Node<T>) -> bool {
        self.name == other.name
    }
}

impl<T: PartialEq + Clone> Node<T> {
    pub fn new(name: T) -> Node<T> {
        Node {
            name,
            to: RefCell::new(Vec::with_capacity(100)),
        }
    }
    pub fn push_to(&self, to_name: T, to: Weak<Node<T>>, cost: Option<usize>) -> &Self {
        let mut m = self.to.borrow_mut();
        if m.iter().any(|link| link.to_name == to_name) {
            return self;
        }
        m.push(Link::new(to_name, to, cost));
        self
    }
}
impl<T: Clone> Node<T> {
    pub fn id(&self) -> T {
        self.name.clone()
    }
}

#[derive(Debug, Clone)]
pub struct GraphSearchInput<'a, T: Clone> {
    pub nodes: &'a BTreeMap<T, Rc<Node<T>>>,
    pub from: T,
    pub to: T,
}

impl<'a, T: Clone> GraphSearchInput<'a, T> {
    pub fn new(nodes: &'a BTreeMap<T, Rc<Node<T>>>, from: T, to: T) -> GraphSearchInput<'a, T> {
        GraphSearchInput { nodes, from, to }
    }
}

#[derive(Debug, Default)]
pub struct GraphSearchOutput<T> {
    pub cost: Option<usize>,
    pub path: Vec<T>,
}

impl<T> GraphSearchOutput<T> {
    pub fn new() -> GraphSearchOutput<T> {
        GraphSearchOutput {
            cost: None,
            path: Vec::new(),
        }
    }
}

// finds shortest path by number of connections not cost
pub fn bfs<T: Clone + Debug + Ord>(input: GraphSearchInput<T>) -> Result<GraphSearchOutput<T>> {
    let mut output: GraphSearchOutput<T> = GraphSearchOutput::new();

    let from = input.nodes.get(&input.from);
    let to = input.nodes.get(&input.to);

    if from.is_none() || to.is_none() {
        return Err(Box::new(AOCError::String(format!(
            "From or to is not in the graph, From: {:?}, To: {:?}",
            from, to
        ))));
    }

    let mut distance: BTreeMap<T, usize> = BTreeMap::new();
    let mut previous: BTreeMap<T, T> = BTreeMap::new();
    let mut queue: VecDeque<T> = VecDeque::new();

    queue.push_back(input.from.clone());
    distance.insert(input.from.clone(), 0); //start

    while let Some(node) = queue.pop_front() {
        if node == input.to {
            // found target
            break;
        }

        for link in input.nodes.get(&node).unwrap().to.borrow().iter() {
            let target_node: Rc<Node<T>> = Weak::upgrade(&link.to).unwrap();
            let current_node_distance = distance.get(&node);
            if let Some(current_node_distance) = current_node_distance {
                let candidate = current_node_distance.checked_add(1);
                if candidate.is_none() {
                    return Err(Box::new(AOCError::String(
                        "Cost exceeded usize limit, consider increaseing".to_string(),
                    )));
                }
                let candidate = candidate.unwrap();
                if !distance.contains_key(&target_node.name) {
                    distance.insert(target_node.name.clone(), candidate);
                    previous.insert(target_node.name.clone(), node.clone());
                    queue.push_back(target_node.name.clone());
                }
            }
        }
    }

    if !distance.contains_key(&input.to) {
        return Err(Box::new(AOCError::String(
            "BFS: Path not found".to_string(),
        )));
    }

    let mut path: Vec<T> = Vec::new();

    let mut check_node = Some(input.to.clone());
    while let Some(check_node_name) = check_node {
        path.push(check_node_name.clone());
        let previous_node = previous.get(&check_node_name);
        if let Some(previous_node) = previous_node {
            check_node = Some(previous_node.clone());
        } else {
            check_node = None;
        }
    }

    output.cost = Some(*distance.get(&input.to).unwrap());
    path.reverse();
    output.path = path;

    Ok(output)
}

#[cfg(test)]
mod test;
