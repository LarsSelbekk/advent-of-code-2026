use crate::day_02::part_1;
use itertools::Itertools;
use std::cmp::Reverse;

fn solve(input: &str) -> usize {
    part_1::solve(&longest_rearranged_path(input))
}

fn longest_rearranged_path(input: &str) -> String {
    let mut char_indices = part_1::get_char_indices();
    // since 'r' is the start point, override its index so it is the
    // furthest from 'r'
    char_indices.insert('r', 6);
    input
        .chars()
        .sorted_by_key(|c| Reverse(char_indices[c]))
        .collect()
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(longest_rearranged_path("rybryb"), "rrbbyy");
    assert_eq!(solve("rybryb"), 32);
    assert_eq!(longest_rearranged_path("vrvbvg"), "rvvvbg");
    assert_eq!(solve("vrvbvg"), 33);
    assert_eq!(solve("groovyyoyo"), 55);
    assert_eq!(solve("roygbvroygbvroygbv"), 103);
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 6463);
}

#[test]
fn test_isize_mod() {
    assert_eq!((-2_i32).rem_euclid(5), 3);
}
