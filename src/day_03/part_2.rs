use itertools::Itertools;

fn solve(input: &str) -> usize {
    let map: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|char| char == '#').collect_vec())
        .collect_vec();

    let width = map[0].len();
    let height = map.len();

    let mut squares = 0;

    let is_tree = |from_y: usize, from_x: usize, dy: isize, dx: isize| -> bool {
        let from_x = from_x as isize;
        let from_y = from_y as isize;
        let width = width as isize;
        let height = height as isize;

        let y = from_y + dy;
        let x = from_x + dx;

        y >= 0
            && x >= 0
            && y < height
            && x < width
            && map.get(y as usize).and_then(|row| row.get(x as usize)) == Some(&true)
    };

    for anchor_y in 0..height - 1 {
        for anchor_x in 0..width - 1 {
            if map[anchor_y][anchor_x] {
                for pivot_y in anchor_y..height {
                    for pivot_x in anchor_x + 1..width {
                        if map[pivot_y][pivot_x] {
                            let dy = (pivot_y - anchor_y) as isize;
                            let dx = (pivot_x - anchor_x) as isize;

                            if is_tree(pivot_y, pivot_x, dx, -dy)
                                && is_tree(anchor_y, anchor_x, dx, -dy)
                            {
                                #[cfg(debug_assertions)]
                                print_map(
                                    [
                                        (anchor_y, anchor_x),
                                        (pivot_y, pivot_x),
                                        (pivot_y + (dx as usize), (pivot_x as isize - dy) as usize),
                                        (anchor_y + (dx as usize), (anchor_x as isize - dy) as
                                            usize),
                                    ],
                                    height,
                                    width,
                                );
                                squares += 1
                            }
                        }
                    }
                }
            }
        }
    }

    squares
}

#[cfg(debug_assertions)]
fn print_map(points: [(usize, usize); 4], height: usize, width: usize) {
    dbg!(height, width);
    dbg!(points);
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
