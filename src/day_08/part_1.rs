use itertools::Itertools;

pub fn solve(input: &str) -> String {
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
        - 1;
    let password_len = lines
        .exactly_one()
        .unwrap()
        .split_whitespace()
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut string = seed.to_string();
    let mut step = 0;
    while string.len() < password_start + password_len {
        string.push_str(&string[step..2 * step + 1].chars().rev().collect::<String>());
        step += 1;
    }
    string[password_start..password_start + password_len].to_string()
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(
        solve(
            "Seed: abcde
Password start: 60
Password length: 8",
        ),
        "dceacbed"
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), "mfbscpmknbskmfbs");
}
