use crate::day_05::part_1;
use itertools::Itertools;
use std::collections::HashSet;
use std::iter;

pub fn solve(input: &str) -> usize {
    let ops = part_1::parse_ops(input).collect_vec();

    let mut to_explore = iter::once(0usize).collect::<HashSet<_>>();
    let mut explored = HashSet::new();

    while let Some(&current) = to_explore.iter().next() {
        to_explore.remove(&current);
        explored.insert(current);
        for op in ops.iter() {
            let next = op.apply_to(current);
            if next < 10_000 && !explored.contains(&next) && !to_explore.contains(&next) {
                to_explore.insert(next);
            }
        }
    }

    explored.iter().sum()
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(solve("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 40752998);
}
