use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

const SQUARE_NEIGHBORS: [(i8, i8); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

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

        let start_poses = (0..height as u8)
            .cartesian_product(0..width as u8)
            .filter(|&(y, x)| board[y as usize][x as usize] == '@')
            .collect_vec();

        let mut queue = BinaryHeap::from([(
            Reverse(heuristic(&board, &start_poses)),
            Reverse(0),
            start_poses.clone(),
        )]);
        let mut visited = HashSet::from([start_poses.clone()]);

        loop {
            let (_, Reverse(steps), robot_poses) = queue.pop().unwrap();
            if is_goal_state(&robot_poses, &board) {
                product *= steps;

                dbg!(steps);
                break;
            }

            let valid_moves = SQUARE_NEIGHBORS
                .iter()
                .map(|&dir| {
                    robot_poses
                        .iter()
                        .map(|robot_pos| {
                            let next_pos = tup_add(*robot_pos, dir);
                            if let Some(next_pos) = next_pos
                                && matches!(
                                    board[next_pos.0 as usize][next_pos.1 as usize],
                                    '.' | '@' | 'S'
                                )
                            {
                                next_pos
                            } else {
                                *robot_pos
                            }
                        })
                        .collect_vec()
                })
                .filter(|robot_poses| !visited.contains(robot_poses))
                .collect_vec();

            visited.extend(valid_moves.clone());
            queue.extend(valid_moves.iter().map(|robot_poses| {
                (
                    Reverse(steps + 1 + heuristic(&board, robot_poses)),
                    Reverse(steps + 1),
                    robot_poses.clone(),
                )
            }));
        }

        if lines.next().is_none() {
            break;
        }
    }
    product
}

fn heuristic(board: &Vec<Vec<char>>, robot_poses: &Vec<(u8, u8)>) -> usize {
    robot_poses
        .iter()
        .map(|robot_pos| distance_to_goal(board, *robot_pos))
        .max()
        .unwrap()
}

fn distance_to_goal(board: &Vec<Vec<char>>, robot_pos: (u8, u8)) -> usize {
    let mut queue = BinaryHeap::from([(Reverse(0), robot_pos)]);
    let mut visited = HashSet::from([robot_pos]);

    while let Some((Reverse(steps), robot_pos)) = queue.pop() {
        if board[robot_pos.0 as usize][robot_pos.1 as usize] == 'S' {
            return steps;
        }

        let valid_moves = SQUARE_NEIGHBORS
            .iter()
            .filter_map(|&dir| {
                tup_add(robot_pos, dir)
                    .filter(|next_pos| matches!(board[next_pos.0 as usize][next_pos.1 as usize], '.' |
                        '@' | 'S'))
            })
            .filter(|robot_pos| !visited.contains(robot_pos))
            .collect_vec();
        visited.extend(valid_moves.clone());
        queue.extend(
            valid_moves
                .into_iter()
                .map(|robot_pos| (Reverse(steps + 1), robot_pos)),
        );
    }

    panic!()
}

fn tup_add(a: (u8, u8), b: (i8, i8)) -> Option<(u8, u8)> {
    Some((a.0.checked_add_signed(b.0)?, a.1.checked_add_signed(b.1)?))
}

fn is_goal_state(robot_poses: &Vec<(u8, u8)>, board: &Vec<Vec<char>>) -> bool {
    robot_poses
        .iter()
        .all(|robot_pos| board[robot_pos.0 as usize][robot_pos.1 as usize] == 'S')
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
    assert_eq!(solve(include_str!("input.txt")), 735664800);
}
