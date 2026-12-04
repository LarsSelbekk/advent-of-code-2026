use itertools::Itertools;
use std::collections::HashSet;
use std::iter;

pub fn solve(input: &str) -> usize {
    input
        .lines()
        .map(|line| {
            (1..line.len())
                .find(|&substring_len| {
                    (0..substring_len).all(|char_index_in_substring| {
                        let potential_chars_for_index = line
                            .chars()
                            .chunks(substring_len)
                            .into_iter()
                            .map(|mut chunk| chunk.nth(char_index_in_substring).unwrap_or('?'))
                            .collect::<HashSet<char>>();
                        potential_chars_for_index.len() == 1
                            || potential_chars_for_index.len() == 2
                                && potential_chars_for_index.contains(&'?')
                    })
                })
                .unwrap_or(line.len())
        })
        .sum()
}

#[allow(unused)]
pub fn print_answer() {
    println!("{}", solve(include_str!("input.txt")))
}

#[test]
fn test_example() {
    assert_eq!(solve("?rv"), 2);
    assert_eq!(solve("o??v???y"), 5);
    assert_eq!(solve("??bg?v??"), 4);
    assert_eq!(solve("??b?????"), 1);
    assert_eq!(solve("???"), 1);
    assert_eq!(
        solve(
            "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
        ),
        16
    );
}

#[test]
fn test_actual() {
    assert_eq!(solve(include_str!("input.txt")), 7990);
}
