use itertools::Itertools;
use std::cmp::min;

pub fn solve(input: &str) -> usize {
    let map: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|char| char == '#').collect_vec())
        .collect_vec();

    let width = map[0].len();
    let height = map.len();

    let mut squares = 0;

    for top in 0..height - 1 {
        for left in 0..width - 1 {
            if map[top][left] {
                for side_width in 1..min(width - left, height - top) {
                    let bottom = top + side_width;
                    let right = left + side_width;
                    if map[bottom][left] && map[top][right] && map[bottom][right] {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(
        solve(
            "#...#
.....
.....
.....
#...#"
        ),
        1
    );
    assert_eq!(
        solve(
            ".#..#
.....
.....
.#..#
....."
        ),
        1
    );
    assert_eq!(
        solve(
            ".....
.....
.##..
.##..
.....
"
        ),
        1
    );
    assert_eq!(
        solve(
            "#.###
.##.#
##.##
.#.#.
.##.#"
        ),
        1
    );

    assert_eq!(
        solve(
            "#..#
.##.
.##.
#..#"
        ),
        2
    );
    assert_eq!(
        solve(
            "#...#
.....
..#.#
.....
#.#.#"
        ),
        2
    );
    assert_eq!(
        solve(
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
        ),
        2
    );
    assert_eq!(
        solve(
            ".##..
.##.#
.....
#.##.
..##."
        ),
        2
    );

    assert_eq!(
        solve(
            "#.#.#
.....
#.#.#
.....
#.#.#"
        ),
        5
    );
    assert_eq!(
        solve(
            "#####
#####
#####
#####
#####"
        ),
        30
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 357);
}
