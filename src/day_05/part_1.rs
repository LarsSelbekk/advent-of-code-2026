use itertools::Itertools;

pub fn solve(input: &str) -> usize {
    let ops = parse_ops(input).collect_vec();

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
                .map(|permutation| permutation.iter().fold(0, |acc, op| op.apply_to(acc)))
        })
        .unique()
        .sum()
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Op {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl Op {
    pub fn apply_to(&self, number: usize) -> usize {
        match self {
            Op::Digit(d) => (number.to_string() + &d.to_string()).parse().unwrap(),
            Op::Multiply(d) => number * d,
            Op::Divide(d) => number / d,
            Op::Replace(from, to) => number
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{:o}", number).parse().unwrap(),
            Op::Bksp => number / 10,
        }
    }
}

impl TryFrom<&str> for Op {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let inner = value[1..value.len() - 1].to_owned();
        Ok(match inner.len() {
            1 => Op::Digit(inner.parse().unwrap()),
            2 if inner.chars().next().unwrap() == '*' => Op::Multiply(inner[1..].parse().unwrap()),
            2 if inner.chars().next().unwrap() == '/' => Op::Divide(inner[1..].parse().unwrap()),
            3 => Op::Oct,
            4 if inner == "bksp" => Op::Bksp,
            4 => Op::Replace(inner[0..1].parse().unwrap(), inner[3..].parse().unwrap()),
            _ => Err(())?,
        })
    }
}

pub fn parse_ops(input: &str) -> impl Iterator<Item = Op> {
    input
        .split_whitespace()
        .map(|word| word.try_into().unwrap())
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
