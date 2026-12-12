use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::{assert_matches, iter};

const SQUARE_NEIGHBORS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

pub fn solve(input: &str) -> usize {
    let mut lines = input.lines();
    let mut product = 1;

    loop {
        let board = lines
            .take_while_ref(|line| !line.is_empty())
            .map(|line| line.chars().collect_vec())
            .collect_vec();
        let height = board.len();
        let width = board[0].len();

        let start_poses = (0..height)
            .cartesian_product(0..width)
            .filter(|&(y, x)| board[y][x] == '@')
            .collect_vec();

        let mut queue = BinaryHeap::from([(Reverse(0), start_poses.clone())]);
        let mut visited = HashSet::from([start_poses.clone()]);
        // let mut shortest_parent = HashMap::<usize, usize>::new();

        loop {
            let (Reverse(steps), robot_poses) = queue.pop().unwrap();
            // dbg!(steps, &robot_poses);
            if is_goal_state(&robot_poses, &board) {
                product *= steps;

                dbg!(steps);
                /*
                dbg!(steps, to_robot_poses(node, height, width, num_robots),);
                let maps = iter::successors(Some(node), |node| shortest_parent.get(node).copied())
                    .map(|node| to_robot_poses(node, height, width, num_robots))
                    .map(|robot_poses| print_board(&board, &robot_poses))
                    .collect_vec()
                    .into_iter()
                    .rev()
                    .collect_vec();
                for map in maps {
                    println!("{}", map);
                    println!();
                } */
                break;
            }

            // let robot_poses = to_robot_poses(node, height, width, num_robots);
            let valid_moves = SQUARE_NEIGHBORS
                .iter()
                .map(|&dir| {
                    robot_poses
                        .iter()
                        .map(|robot_pos| {
                            let next_pos = tup_add(*robot_pos, dir);
                            if let Some(next_pos) = next_pos
                                && matches!(board[next_pos.0][next_pos.1], '.' | '@' | 'S')
                            {
                                next_pos
                            } else {
                                *robot_pos
                            }
                        })
                        .collect_vec()
                })
                // .map(|robot_poses| to_node_id(&robot_poses, height, width))
                .filter(|robot_poses| !visited.contains(robot_poses))
                .collect_vec();

            visited.extend(valid_moves.clone());
            queue.extend(
                valid_moves
                    .iter()
                    .map(|robot_poses| (Reverse(steps + 1), robot_poses.clone())),
            );
            // shortest_parent.extend(valid_moves.iter().map(|new_node_id| (*new_node_id, node)));
        }

        if lines.next().is_none() {
            break;
        }
    }
    product
}

fn print_board(board: &Vec<Vec<char>>, robot_poses: &Vec<(usize, usize)>) -> String {
    board
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(|(x, &square)| {
                    if robot_poses.contains(&(y, x)) {
                        '@'
                    } else if square == '@' {
                        '.'
                    } else {
                        square
                    }
                })
                .collect::<String>()
        })
        .join("\n")
}

fn tup_add(a: (usize, usize), b: (isize, isize)) -> Option<(usize, usize)> {
    Some((a.0.checked_add_signed(b.0)?, a.1.checked_add_signed(b.1)?))
}

fn is_goal_state(robot_poses: &Vec<(usize, usize)>, board: &Vec<Vec<char>>) -> bool {
    robot_poses
        .iter()
        .all(|robot_pos| board[robot_pos.0][robot_pos.1] == 'S')
}

fn to_node_id(robot_poses: &Vec<(usize, usize)>, height: usize, width: usize) -> usize {
    robot_poses
        .iter()
        .enumerate()
        .map(|(i, (y, x))| (width * height).pow(i as u32) * (width * y + x))
        .sum()
}

fn to_robot_poses(
    node_id: usize,
    height: usize,
    width: usize,
    num_robots: usize,
) -> Vec<(usize, usize)> {
    let size = width * height;
    (0..num_robots)
        .map(|i| node_id / (size.pow(i as u32)) % size)
        .map(|coord| (coord / width, coord % width))
        .collect_vec()
}

#[test]
fn test_node_id() {
    assert_eq!(to_node_id(&vec![(1, 1)], 4, 5), 1 * 5 + 1);
    assert_eq!(
        to_node_id(&vec![(1, 1), (3, 2), (3, 7)], 4, 5),
        1 * 5 + 1 + 20 * (3 * 5 + 2) + 20 * 20 * (3 * 5 + 7)
    );

    assert_matches!(to_robot_poses(1 * 5 + 1, 4, 5, 1).as_slice(), &[(1, 1)]);
    assert_eq!(
        to_robot_poses(
            1 * 5 + 1 + 20 * (3 * 5 + 2) + 20 * 20 * (3 * 5 + 1),
            4,
            5,
            3
        ),
        &[(1, 1), (3, 2), (3, 1)]
    );
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(
        solve(
            "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
        ),
        11424
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 36443889664);
}
