use itertools::Itertools;
use std::collections::{BinaryHeap, HashSet};
use std::fmt::{Debug, Formatter, Write};

const SQUARE_NEIGHBORS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

#[derive(Eq, PartialEq)]
enum Square {
    Unknown,
    Obstruction,
    TopBottom,
    LeftRight,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl TryFrom<char> for Square {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Unknown),
            'L' => Ok(Self::TopRight),
            'F' => Ok(Self::BottomRight),
            'J' => Ok(Self::TopLeft),
            '7' => Ok(Self::BottomLeft),
            '|' => Ok(Self::TopBottom),
            '-' => Ok(Self::LeftRight),
            _ => Err(()),
        }
    }
}

impl Square {
    fn get_compute_time(&self, pos: (usize, usize)) -> usize {
        (match self {
            Square::Unknown | Square::Obstruction => 0,
            Square::TopBottom => 2,
            Square::LeftRight => 3,
            Square::BottomRight => 5,
            Square::BottomLeft => 7,
            Square::TopRight => 11,
            Square::TopLeft => 13,
        }) * (1 + pos.0 + pos.1 * 1000)
    }

    fn is_connected(&self, direction: (isize, isize)) -> bool {
        matches!(
            (direction, self),
            (
                (1, 0),
                Square::TopBottom | Square::BottomLeft | Square::BottomRight
            ) | (
                (0, 1),
                Square::TopRight | Square::LeftRight | Square::BottomRight
            ) | (
                (-1, 0),
                Square::TopBottom | Square::TopLeft | Square::TopRight
            ) | (
                (0, -1),
                Square::BottomLeft | Square::LeftRight | Square::TopLeft
            )
        )
    }
}

impl Debug for Square {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Self::Obstruction => '#',
            Self::Unknown => '.',
            Self::TopRight => 'L',
            Self::BottomRight => 'F',
            Self::TopLeft => 'J',
            Self::BottomLeft => '7',
            Self::TopBottom => '|',
            Self::LeftRight => '-',
        })
    }
}

pub fn solve(input: &str) -> usize {
    improve_board(parse_board(input))
        .iter()
        .enumerate()
        .flat_map(|(row_i, row)| {
            row.iter()
                .enumerate()
                .map(move |(col_i, square)| ((row_i, col_i), square))
        })
        .map(|(pos, square)| square.get_compute_time(pos))
        .sum()
}

struct NeighborRef<'a> {
    pos: (usize, usize),
    direction: (isize, isize),
    square: &'a Square,
}

fn improve_board(mut board: Vec<Vec<Square>>) -> Vec<Vec<Square>> {
    let mut to_improve_queue = board
        .iter()
        .enumerate()
        .flat_map(|(row_i, row)| {
            row.iter()
                .enumerate()
                .map(move |(col_i, square)| ((row_i, col_i), square))
        })
        .filter(|(_, square)| **square == Square::Unknown)
        .map(|(coords, _)| coords)
        .collect::<BinaryHeap<_>>();

    let mut in_queue = to_improve_queue.iter().copied().collect::<HashSet<_>>();

    while let Some(to_improve) = to_improve_queue.pop() {
        in_queue.remove(&to_improve);
        assert_eq!(board[to_improve.0][to_improve.1], Square::Unknown);
        let neighbors = SQUARE_NEIGHBORS
            .iter()
            .filter_map(|&direction| {
                tup_add(to_improve, direction, board.len()).map(|pos| NeighborRef {
                    direction,
                    pos,
                    square: &board[pos.0][pos.1],
                })
            })
            .collect_vec();
        let connected_neighbors = neighbors
            .iter()
            .filter(|&neighbor| neighbor.square.is_connected(tup_inv(neighbor.direction)))
            .collect_vec();
        let unknown_neighbors = neighbors
            .iter()
            .filter(|&neighbor| neighbor.square == &Square::Unknown)
            .collect_vec();

        let expand_to = match (connected_neighbors.as_slice(), unknown_neighbors.as_slice()) {
            (&[conn_1, conn_2], _) => Some((conn_1, conn_2)),
            (&[conn_1], &[unknown_1]) => Some((conn_1, unknown_1)),
            ([], &[unknown_1, unknown_2]) => Some((unknown_1, unknown_2)),
            _ => None,
        };
        if let Some(expand_to) = expand_to {
            let to_enqueue = unknown_neighbors
                .iter()
                .map(|neighbor| neighbor.pos)
                .filter(|neighbor| !in_queue.contains(neighbor))
                .collect_vec();
            to_improve_queue.extend(to_enqueue.iter());
            in_queue.extend(to_enqueue.iter());
            board[to_improve.0][to_improve.1] =
                get_matching_square(expand_to.0.direction, expand_to.1.direction);
        }
    }

    board
}

fn get_matching_square(dir_1: (isize, isize), dir_2: (isize, isize)) -> Square {
    match [dir_1, dir_2].iter().sorted().collect_array().unwrap() {
        [(0, -1), (0, 1)] => Square::LeftRight,
        [(-1, 0), (1, 0)] => Square::TopBottom,
        [(-1, 0), (0, 1)] => Square::TopRight,
        [(0, -1), (1, 0)] => Square::BottomLeft,
        [(-1, 0), (0, -1)] => Square::TopLeft,
        [(0, 1), (1, 0)] => Square::BottomRight,
        _ => panic!(),
    }
}

fn tup_inv(tup: (isize, isize)) -> (isize, isize) {
    (-tup.0, -tup.1)
}

fn tup_add(a: (usize, usize), b: (isize, isize), max: usize) -> Option<(usize, usize)> {
    Some((
        a.0.checked_add_signed(b.0).filter(|&y| y < max)?,
        a.1.checked_add_signed(b.1).filter(|&x| x < max)?,
    ))
}

fn solve_board(input: &str) -> String {
    print_board(&improve_board(parse_board(input)))
}

fn print_board(board: &Vec<Vec<Square>>) -> String {
    board
        .iter()
        .map(|line| line.iter().map(|s| format!("{:?}", s)).collect::<String>())
        .join("\n")
}

fn parse_board(input: &str) -> Vec<Vec<Square>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c.try_into().unwrap()).collect())
        .collect()
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(
        solve_board(
            "...#..
......
F...F.
L..7..
......
...#..",
        ),
        "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ"
    );
    assert_eq!(
        solve(
            "...#..
......
F...F.
L..7..
......
...#..",
        ),
        290521
    );

    assert_eq!(
        solve(
            "F-7
|#|
L-J",
        ),
        50104
    );
    assert_eq!(
        solve_board(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        ),
        "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"
    );
    assert_eq!(
        solve(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        ),
        1853455
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 8058812105);
}
