use itertools::Itertools;
use std::collections::HashMap;
use std::iter;

fn solve(input: &str) -> usize {
    let char_indices: HashMap<char, isize> = "roygbv"
        .char_indices()
        .map(|(index, char)| (char, index as _))
        .collect();
    iter::once('r')
        .chain(input.chars())
        .map(|c| char_indices[&c])
        .tuple_windows()
        .map(|(from, to)| distance(from, to, &char_indices))
        .sum::<isize>() as usize
}

fn distance(from: isize, to: isize, char_indices: &HashMap<char, isize>) -> isize {
    (to - from - 1).rem_euclid(char_indices.len() as isize) + 1
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(solve("obbvb"), 16);
    assert_eq!(solve("roygbv"), 11);
    assert_eq!(solve("vbgyor"), 30);
    assert_eq!(solve("vvvvvv"), 35);
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 122120325);
}

#[test]
fn test_distance() {
    let char_indices: HashMap<char, isize> = "roygbv"
        .char_indices()
        .map(|(index, char)| (char, index as _))
        .collect();
    assert_eq!(distance(0, 0, &char_indices), 6);
    assert_eq!(distance(0, 1, &char_indices), 1);
    assert_eq!(distance(0, 5, &char_indices), 5);
    assert_eq!(distance(5, 5, &char_indices), 6);
    assert_eq!(distance(5, 0, &char_indices), 1);
    assert_eq!(distance(5, 4, &char_indices), 5);
}

#[test]
fn test_char_indices() {
    let char_indices: HashMap<char, isize> = "roygbv"
        .char_indices()
        .map(|(index, char)| (char, index as _))
        .collect();
    assert_eq!(char_indices.get(&'r'), Some(&0));
    assert_eq!(char_indices.get(&'o'), Some(&1));
    assert_eq!(char_indices.get(&'y'), Some(&2));
    assert_eq!(char_indices.get(&'g'), Some(&3));
    assert_eq!(char_indices.get(&'b'), Some(&4));
    assert_eq!(char_indices.get(&'v'), Some(&5));
}

#[test]
fn test_isize_mod() {
    assert_eq!((-2_i32).rem_euclid(5), 3);
}
