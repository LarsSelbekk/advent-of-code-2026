use crate::day_04::part_1;

fn solve(input: &str) -> usize {
    part_1::solve(&input.replace('\n', ""))
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(
        solve(
            "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
        ),
        16
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 1729);
}
