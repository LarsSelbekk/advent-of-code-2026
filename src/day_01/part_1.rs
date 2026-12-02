use itertools::Itertools;

pub fn solve(input: &str) -> usize {
    input
        .lines()
        .map(|i| i.parse::<usize>().unwrap())
        .counts()
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(number, _)| number)
        .product()
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(
        solve(
            "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
        ),
        186276
    )
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 122120325);
}
