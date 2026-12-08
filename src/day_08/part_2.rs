use itertools::Itertools;

pub fn solve(input: &str, expert_mode: bool) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_whitespace().nth(1).unwrap();
    let password_start = lines
        .next()
        .unwrap()
        .split_whitespace()
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1
        + if expert_mode { 100_000_000_000_000 } else { 0 };
    let password_len = lines
        .exactly_one()
        .unwrap()
        .split_whitespace()
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();

    (password_start..password_start + password_len)
        .map(|index| seed.chars().nth(original_index(seed.len(), index)).unwrap())
        .collect::<String>()
}

fn original_index(seed_len: usize, index: usize) -> usize {
    if index < seed_len {
        index
    } else {
        let steps_to_get_to_index: usize = steps_to_get_to_index(seed_len, index);
        let step_length = steps_to_get_to_index;
        let step_start_index = seed_len + (step_length - 1) * step_length / 2;
        let index_in_step = index % step_start_index;
        let unreversed_index_in_step = step_length - index_in_step - 1;

        let previous_step_index = steps_to_get_to_index - 1;
        let previous_index = previous_step_index + unreversed_index_in_step;

        original_index(seed_len, previous_index)
    }
}

// s = seed_len, n = steps_to_get_to_index, i = index
// s - 1 + n(n+1)/2 >= i
// n^2 + n - 2*(i-l+1) >= 0
// n >= (-1 + sqrt(1 + 8*(i-s+1))) / 2
fn steps_to_get_to_index(seed_len: usize, index: usize) -> usize {
    if index < seed_len {
        0
    } else {
        ((((1 + 8 * (index - seed_len + 1)) as f32).sqrt() - 1.) / 2.).ceil() as usize
    }
}

#[test]
fn test_steps_to_get_to_index() {
    assert_eq!(steps_to_get_to_index(5, 0), 0);
    assert_eq!(steps_to_get_to_index(5, 1), 0);
    assert_eq!(steps_to_get_to_index(5, 2), 0);
    assert_eq!(steps_to_get_to_index(5, 3), 0);
    assert_eq!(steps_to_get_to_index(5, 4), 0);
    assert_eq!(steps_to_get_to_index(5, 5), 1);
    assert_eq!(steps_to_get_to_index(5, 6), 2);
    assert_eq!(steps_to_get_to_index(5, 7), 2);
    assert_eq!(steps_to_get_to_index(5, 8), 3);
    assert_eq!(steps_to_get_to_index(5, 9), 3);
    assert_eq!(steps_to_get_to_index(5, 10), 3);
    assert_eq!(steps_to_get_to_index(5, 11), 4);
    assert_eq!(steps_to_get_to_index(5, 11), 4);
    assert_eq!(steps_to_get_to_index(5, 11), 4);
    assert_eq!(steps_to_get_to_index(5, 11), 4);
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt"), true))
}

#[test]
fn test_example() {
    assert_eq!(
        solve(
            "Seed: abcde
Password start: 60
Password length: 8",
            true
        ),
        "edebcaac"
    );
}

#[test]
fn test_part_1() {
    assert_eq!(
        solve(
            "Seed: abcde
Password start: 60
Password length: 8",
            false
        ),
        "dceacbed"
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt"), true), "kcpmmksbnkcpbfmb");
}
