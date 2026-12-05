use itertools::Itertools;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Op {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

pub fn solve(input: &str) -> usize {
    let ops = input
        .split_whitespace()
        .map(|word| word[1..word.len() - 1].to_owned())
        .map(|op| match op.len() {
            1 => Op::Digit(op.parse().unwrap()),
            2 if op.chars().next().unwrap() == '*' => Op::Multiply(op[1..].parse().unwrap()),
            2 if op.chars().next().unwrap() == '/' => Op::Divide(op[1..].parse().unwrap()),
            3 => Op::Oct,
            4 if op == "bksp" => Op::Bksp,
            4 => Op::Replace(op[0..1].parse().unwrap(), op[3..].parse().unwrap()),
            _ => unreachable!(),
        })
        .collect_vec();

    (1..=3)
        .flat_map(|num_ops| {
            ops.iter()
                .cloned()
                .combinations_with_replacement(num_ops)
                .flat_map(move |combination| {
                    combination
                        .iter()
                        .cloned()
                        .permutations(num_ops)
                        .collect_vec()
                })
                .map(|permutation| compute(&*permutation))
        })
        .unique()
        .sum()
}

fn compute(permutation: &[Op]) -> usize {
    permutation.iter().fold(0, |acc, op| match op {
        Op::Digit(d) => (acc.to_string() + &d.to_string()).parse().unwrap(),
        Op::Multiply(d) => acc * d,
        Op::Divide(d) => acc / d,
        Op::Replace(from, to) => acc
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Op::Oct => format!("{:o}", acc).parse().unwrap(),
        Op::Bksp => acc / 10,
    })
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(solve("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 18827);
}
