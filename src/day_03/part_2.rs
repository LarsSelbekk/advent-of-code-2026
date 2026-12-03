use itertools::Itertools;

fn solve(input: &str) -> usize {
    let map: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|char| char == '#').collect_vec())
        .collect_vec();

    let width = map[0].len();
    let height = map.len();

    let rotate = |from: (usize, usize), dy: usize, dx: usize| -> Option<(usize, usize)> {
        let res = (from.0 + dx, from.1.checked_sub(dy)?);
        if res.0 < height && res.1 < width {
            Some(res)
        } else {
            None
        }
    };

    (0..height - 1)
        .cartesian_product(0..width - 1)
        .filter(|anchor| map[anchor.0][anchor.1])
        .flat_map(|anchor| {
            (anchor.0..height)
                .cartesian_product(anchor.1 + 1..width)
                .filter(|pivot| map[pivot.0][pivot.1])
                .map(move |pivot| {
                    let dy = pivot.0 - anchor.0;
                    let dx = pivot.1 - anchor.1;

                    (rotate(pivot, dy, dx), rotate(anchor, dy, dx))
                })
                .filter_map(|(c, d)| match (c, d) {
                    (Some(c), Some(d)) if map[c.0][c.1] && map[d.0][d.1] => Some(()),
                    _ => None,
                })
        })
        .count()
}

#[cfg(debug_assertions)]
fn print_map(points: [(usize, usize); 4], height: usize, width: usize) {
    for y in 0..height {
        println!(
            "{}",
            (0..width)
                .map(|x| if points.contains(&(y, x)) { "# " } else { ". " })
                .collect::<String>()
        );
    }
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
            ".#...
....#
.....
#....
...#."
        ),
        1
    );
    assert_eq!(
        solve(
            "..#..
.....
#...#
.....
..#.."
        ),
        1
    );
    assert_eq!(
        solve(
            "....#..
.......
#......
.......
......#
.......
..#...."
        ),
        1
    );

    assert_eq!(
        solve(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
        ),
        6
    );
    assert_eq!(
        solve(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
        ),
        6
    );

    assert_eq!(
        solve(
            "#.###
.##.#
##.##
.#.#.
.##.#"
        ),
        5
    );
    assert_eq!(
        solve(
            "#######
#######
#######
#######
#######
#######
#######"
        ),
        196
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 1588);
}
