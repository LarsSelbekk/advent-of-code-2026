use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

pub fn solve(input: &str) -> usize {
    let edges = input
        .lines()
        .flat_map(|line| {
            let (node, edges) = line.split_once('-').unwrap();
            let from = node.parse().unwrap();
            edges
                .split(',')
                .map(|dest_node| dest_node.parse().unwrap())
                .flat_map(move |to| [(from, to), (to, from)])
        })
        .into_group_map();

    let edge_nodes = edges
        .iter()
        .filter_map(|(node, edges)| {
            if edges.len() < 4 {
                Some(Reverse((0, *node)))
            } else {
                None
            }
        })
        .collect_vec();

    let mut visited = edge_nodes
        .iter()
        .map(|Reverse((_, node))| *node)
        .collect::<HashSet<_>>();
    let mut queue = BinaryHeap::from(edge_nodes);

    while let Some(Reverse((distance_from_edge, node))) = queue.pop() {
        let neighbors = edges.get(&node).unwrap();
        let to_add = neighbors
            .iter()
            .copied()
            .filter(|neighbor| !visited.contains(neighbor))
            .map(|neighbor| Reverse((distance_from_edge + 1, neighbor)))
            .collect_vec();
        visited.extend(to_add.iter().map(|Reverse((_, node))| *node));
        queue.extend(to_add);

        if queue.is_empty() {
            return node
        }
    }

    unreachable!()
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(
        solve(
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        ),
        6
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 1125);
}
