use std::collections::{HashMap,HashSet};
use utils::process_file;
use regex::regex;

fn main() {
    if let Some(input) = process_file("2026", "7") {
        println!("{:?}", build_tree(input));
    }
}

#[derive(PartialEq, Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(PartialEq, Debug)]
enum StackBlock {
    Op(String),
    Point(Point),
}

#[derive(PartialEq, Debug)]
struct Node {
    id: String,
    op: Option<String>,
    val: Option<Point>,
    child1: Option<Box<Self>>,
    child2: Option<Box<Self>>,
}

fn build_tree(input: Vec<String>) -> HashMap<String, Node> {
    let mut nodes: HashMap<String, Node> = HashMap::new();
    let mut next_nodes: Vec<String> = vec!["SHOVEL".to_string()];
    let mut seen_stack: HashSet<String> = HashSet::new();
    let mut family_tree: Vec<String> = vec![];

    let new_id = &next_nodes.pop().unwrap_or("asdf".to_string());
    for line in &input {
        if line.contains(new_id) {
            let mut shovel = parse_node(line);
            nodes.insert(new_id.to_string(), shovel.0);
            dbg!(&shovel.1);
            for id in shovel.1 {
                if seen_stack.contains(&id) {
                    next_nodes.push(id);
                }
            }
        }
    }

    loop {
        let new_id = &next_nodes.pop().unwrap_or("asdf".to_string());
        for line in &input {
            if line.contains(new_id) {
                let _shovel = parse_node(line);
            }
        }

        if next_nodes.is_empty() {
            break;
        }
    }

    dbg!(&nodes);
    nodes
}


fn build_op_stack(_input: &Node) -> Vec<StackBlock> {
    todo!();
}

fn run_op_stack(_input: Vec<StackBlock>) -> Point {
    todo!();
}

fn parse_node(input: &str) -> (Node, Vec<String>) {
    // TODO! This is atrocious. Fix it
    if input.contains("from") {
        let re = regex!(r"(\w) is ([0-9\+\-]+),([0-9\+\-]+) from ([A-z])");
        let found = re.captures(input).expect("not found");
        return (
            Node {
                id: found.get(1).expect("not found").as_str().to_string(),
                op: Some("delta".to_string()),
                val: Some(Point {
                    x: found.get(2).expect("not found").as_str().parse::<i32>().expect("couldn' convert"),
                    y: found.get(3).expect("not found").as_str().parse::<i32>().expect("couldn' convert"),
                }),
                child1: None,
                child2: None,
            },
            vec![found.get(4).expect("not found").as_str().to_string()],
        );
    } else if input.contains("between") {
        let re = regex!(r"(\w) is between ([A-Z]+) and ([A-Z]+)");
        let found = re.captures(input).expect("not found");
        return (
            Node {
                id: found.get(1).expect("not found").as_str().to_string(),
                op: Some("avg".to_string()),
                val: None,
                child1: None,
                child2: None,
            },
            vec![
                found.get(2).expect("not found").as_str().to_string(),
                found.get(3).expect("not found").as_str().to_string(),
            ],
        );
    }
    let re = regex!(r"(\w+) is at ([0-9]+),([0-9]+)");
    let found = re.captures(input).expect("not found");
    (
        Node {
            id: found.get(1).expect("not found").as_str().to_string(),
            op: None,
            val: Some(Point {
                x: found.get(2).expect("not found").as_str().parse::<i32>().expect("couldn't parse"),
                y: found.get(3).expect("not found").as_str().parse::<i32>().expect("couldn't parse"),
            }),
            child1: None,
            child2: None,
        },
        vec![],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_tree_and_build_op_stack() {
        let input = vec![
            "A is at 10606,13707".to_string(),
            "B is +17,-161 from A".to_string(),
            "C is -91,+60 from D".to_string(),
            "E is at 10379,13888".to_string(),
            "G is +0,-0 from H".to_string(),
            "SHOVEL is between F and C".to_string(),
            "F is at 9960,13817".to_string(),
            "D is between E and B".to_string(),
        ];

        let tree = build_tree(input);
        assert_eq!(tree.get("SHOVEL").expect("tree has no shovel").child1.as_ref().expect("fuck").id, "F".to_string());

        let expected = vec![
            StackBlock::Op("a".to_string()),
            StackBlock::Point(Point { x: 9960, y: 13817 }),
            StackBlock::Op("d".to_string()),
            StackBlock::Op("a".to_string()),
            StackBlock::Point(Point { x: 10379, y: 13888 }),
            StackBlock::Op("d".to_string()),
            StackBlock::Point(Point { x: 10606, y: 13707 }),
        ];

        assert_eq!(build_op_stack(&tree.get("SHOVEL").expect("couldn't find shovel")), expected);
    }

    #[test]
    fn test_run_op_stack() {
        let op_stack = vec![
            StackBlock::Op("a".to_string()),
            StackBlock::Point(Point { x: 9960, y: 13817 }),
            StackBlock::Op("d".to_string()),
            StackBlock::Op("a".to_string()),
            StackBlock::Point(Point { x: 10379, y: 13888 }),
            StackBlock::Op("d".to_string()),
            StackBlock::Point(Point { x: 10606, y: 13707 }),
        ];

        assert_eq!(run_op_stack(op_stack), Point { x: 10185, y: 13797 });
    }

    #[test]
    fn test_parse_node() {
        let a = "A is at 10606,13707".to_string();
        //let b = "B is +17,-161 from A".to_string();
        //let c = "D is between E and B".to_string();

        assert_eq!(parse_node(&a), (Node{id: "A".to_string(), op: None, val: Some(Point{x: 10606, y: 13707}), child1: None, child2: None}, vec![]));
    }
}
