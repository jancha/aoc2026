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

#[derive(Debug, Clone)]
enum Sign {
    Plus,
    Minus,
}

impl Sign {
    fn mutate(&self, val: isize) -> isize {
        match self {
            Sign::Plus => val,
            Sign::Minus => -val,
        }
    }
}

#[derive(Debug, Clone)]
enum Transform {
    XY(Sign, Sign),
    YX(Sign, Sign),
}

impl Transform {
    fn mutate(&self, val: (isize, isize)) -> (isize, isize) {
        match self {
            Transform::XY(sign_a, sign_b) => (sign_a.mutate(val.0), sign_b.mutate(val.1)),
            Transform::YX(sign_a, sign_b) => (sign_a.mutate(val.1), sign_b.mutate(val.0)),
        }
    }
}

pub fn solver(file_path: &str, _tx: Option<Sender<Message>>) -> Result<String> {
    let input = fs::read_to_string(file_path)?;
    let mut nodes: BTreeMap<usize, NodeT> = BTreeMap::new();

    // build graph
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

    // determine relative position of corners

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

    // select adjacent coner

    let min_cost = min_cost.unwrap();
    let mut i = (1..4).filter(|x| *x != diagonal_corner);
    let s1 = i.next().unwrap();
    let s1 = corners[s1].name;

    // get relative xy coordinates for the marker points

    let ids = [1, 2, 3];

    let xy: Vec<(isize, isize)> = ids
        .iter()
        .map(|x| get_xy(&nodes, min_cost, corners[0].name, s1, *x))
        .collect();

    // get relative positions among the 1-2, and 1-3

    let vdx: Vec<(isize, isize)> = xy
        .iter()
        .skip(1)
        .take(2)
        .map(|n| (xy[0].0 - n.0, xy[0].1 - n.1))
        .collect();

    //let real = [[11, 20], [10, 22], [12, 20]]; //for test

    // calulate actual relative positions amont 1-2, and 1-3

    let real = [[47, 30], [29, 59], [56, 35]];
    let dx: Vec<(isize, isize)> = real
        .iter()
        .skip(1)
        .map(|n| (real[0][0] - n[0], real[0][1] - n[1]))
        .collect();

    // now find the transformation that corrects the orientation

    let transforms: [Transform; 8] = [
        Transform::XY(Sign::Plus, Sign::Plus),
        Transform::YX(Sign::Minus, Sign::Plus),
        Transform::XY(Sign::Minus, Sign::Minus),
        Transform::YX(Sign::Minus, Sign::Plus),
        Transform::XY(Sign::Minus, Sign::Plus),
        Transform::YX(Sign::Plus, Sign::Plus),
        Transform::XY(Sign::Plus, Sign::Minus),
        Transform::YX(Sign::Minus, Sign::Minus),
    ];

    let mut correct_transform = None;

    for (index, transform) in transforms.iter().enumerate() {
        let mut found = true;
        for (index, i) in vdx.iter().enumerate() {
            let transformed = transform.mutate(*i);
            if transformed != dx[index] {
                found = false;
                break;
            }
        }
        if found {
            correct_transform = Some(index);
        }
    }
    if correct_transform.is_none() {
        return Err(Box::new(AOCError::String(
            "could not find correct transform".to_string(),
        )));
    }

    let correct_transform = correct_transform.unwrap();

    // now
    // let target_node = 7; // for test
    let target_node = 2026;

    let target = get_xy(&nodes, min_cost, corners[0].name, s1, target_node);

    // mutate the target position to correspond the graph rotation

    let target = transforms[correct_transform].mutate(target);

    // mutate the first points potision to correspond the graph rotation

    let xy0 = transforms[correct_transform].mutate(xy[0]);

    // calculate offset for 1st point relative to the graphs position of 1st point

    let offset_x = real[0][0] - xy0.0;
    let offset_y = real[0][1] - xy0.1;

    // determine the target absolute position using mutated target location and update for offset.

    let result = (target.0 + offset_x, target.1 + offset_y);

    Ok(format!("{},{}", result.0, result.1))
}

fn get_xy(
    nodes: &BTreeMap<usize, NodeT>,
    width: usize,
    corner1: usize,
    corner2: usize,
    node: usize,
) -> (isize, isize) {
    if node == corner1 {
        return (0, 0);
    }
    let search_input = GraphSearchInput::new(nodes, corner1, node);
    let search_output1 = bfs(search_input).unwrap();

    let c1 = search_output1.cost.unwrap();

    let search_input = GraphSearchInput::new(nodes, corner2, node);
    let search_output2 = bfs(search_input).unwrap();

    let c2 = search_output2.cost.unwrap();

    let y = (width as isize - c2 as isize + c1 as isize) / 2;
    let x = c1 as isize - y as isize;

    (x, y)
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
