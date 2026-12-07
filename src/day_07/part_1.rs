use itertools::Itertools;
use std::collections::HashMap;

pub fn solve(input: &str, target: &str) -> String {
    let instructions = parse_instructions(input);

    let mut positions = instructions
        .iter()
        .filter_map(|(node, instruction)| {
            if let Instruction::Absolute(coords) = instruction {
                Some((*node, *coords))
            } else {
                None
            }
        })
        .collect::<HashMap<_, _>>();

    let coords = get_position(target, &mut positions, &instructions);
    format!("{},{}", coords.0, coords.1)
}

fn parse_instructions(input: &str) -> HashMap<&str, Instruction<'_>> {
    input
        .lines()
        .map(|line| {
            let words = line.split_whitespace().collect_vec();
            let node = words[0];
            (
                node,
                if words[2] == "at" {
                    Instruction::Absolute(parse_coord(words[3]))
                } else if words[2] == "between" {
                    Instruction::Between(words[3], words[5])
                } else {
                    Instruction::Relative(parse_offset(words[2]), words[4])
                },
            )
        })
        .collect::<HashMap<&str, Instruction>>()
}

fn get_position<'a>(
    target_node: &'a str,
    positions: &mut HashMap<&'a str, (usize, usize)>,
    instructions: &HashMap<&'a str, Instruction<'a>>,
) -> (usize, usize) {
    if let Some(position) = positions.get(target_node) {
        *position
    } else {
        let resolved_coords = match instructions[target_node] {
            Instruction::Absolute(coords) => coords,
            Instruction::Relative(distance, to) => {
                tup_add(get_position(to, positions, instructions), distance)
            }
            Instruction::Between(from, to) => {
                let a = get_position(from, positions, instructions);
                let b = get_position(to, positions, instructions);
                ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
            }
        };
        positions.insert(target_node, resolved_coords);
        resolved_coords
    }
}

enum Instruction<'a> {
    Absolute((usize, usize)),
    Relative((isize, isize), &'a str),
    Between(&'a str, &'a str),
}

fn parse_coord(s: &str) -> (usize, usize) {
    let (left, right) = s.split_once(',').unwrap();
    (left.parse().unwrap(), right.parse().unwrap())
}

fn parse_offset(s: &str) -> (isize, isize) {
    let (left, right) = s.split_once(',').unwrap();
    (left.parse().unwrap(), right.parse().unwrap())
}

fn tup_add(left: (usize, usize), right: (isize, isize)) -> (usize, usize) {
    (
        left.0.checked_add_signed(right.0).unwrap(),
        left.1.checked_add_signed(right.1).unwrap(),
    )
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt"), "SHOVEL"))
}

#[test]
fn test_example() {
    assert_eq!(
        solve(
            "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
            "SHOVEL"
        ),
        "10185,13797"
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt"), "SHOVEL"), "10353,11370");
}
