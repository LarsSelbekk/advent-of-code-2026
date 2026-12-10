use itertools::Itertools;
use petgraph::graph::UnGraph;
use petgraph::prelude::NodeIndex;
use petgraph::{Graph, Undirected, algo};

const NEXT_NEIGHBORS: [(usize, usize); 2] = [(0, 1), (1, 0)];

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

        let graph: Graph<usize, (), Undirected, usize> = UnGraph::from_edges(
            (0..height)
                .cartesian_product(0..width)
                .filter(|&(y, x)| matches!(board[y][x], '@' | 'S' | '.'))
                .cartesian_product(NEXT_NEIGHBORS)
                .filter_map(|((y, x), (dy, dx))| {
                    let n_y = y + dy;
                    let n_x = x + dx;
                    if matches!(
                        board.get(n_y).and_then(|row| row.get(n_x)),
                        Some('@' | 'S' | '.')
                    ) {
                        Some((y * width + x, n_y * width + n_x))
                    } else {
                        None
                    }
                }),
        );

        let start_end_poses = (0..width)
            .cartesian_product(0..height)
            .filter(|&(x, y)| matches!(board[y][x], 'S' | '@'))
            .map(|(x, y)| (y, x))
            .tuples::<((usize, usize), (usize, usize))>()
            .collect_vec();

        product *= start_end_poses
            .iter()
            .map(|(start, end)| {
                algo::astar(
                    &graph,
                    NodeIndex::from(start.0 * width + start.1),
                    |n| (n.index() / width, n.index() % width) == *end,
                    |_| 1,
                    |pos| {
                        (pos.index() / width).abs_diff(end.0)
                            + (pos.index() % width).abs_diff(end.1)
                    },
                )
                .unwrap()
                .0
            })
            .sum::<usize>();

        if lines.next().is_none() {
            break;
        }
    }
    product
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
        48384
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 36443889664);
}
