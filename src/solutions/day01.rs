use std::collections::HashMap;

use crate::input;

pub fn solve() {
    let x = input::file_for_day(1);

    println!("Solution part 1: {}", part_one(&x));
    println!("Solution part 2: {}", part_two(&x));
}

fn part_one(input: &[String]) -> i64 {
    product_of_top_three(input, Frequency::Most)
}

fn part_two(input: &[String]) -> i64 {
    product_of_top_three(input, Frequency::Least)
}

enum Frequency {
    Most,
    Least,
}

fn product_of_top_three(input: &[String], sort: Frequency) -> i64 {
    let mut counts = HashMap::new();

    for value in input
        .iter()
        .map(|line| line.parse::<i64>().expect("not all numbers"))
    {
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut v = counts.iter().collect::<Vec<_>>();

    match sort {
        Frequency::Most => v.sort_by(|a, b| b.1.cmp(a.1)),
        Frequency::Least => v.sort_by(|a, b| a.1.cmp(b.1)),
    }

    v.into_iter().take(3).map(|(v, _)| v).product::<i64>()
}

#[cfg(test)]
mod tests {
    use crate::input;

    static SOLUTION_ONE: i64 = 186276;
    static SOLUTION_TWO: i64 = 193050;
    static TEST_INPUT: &str = r#"
57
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
76
"#;

    #[test]
    fn part_one() {
        let x = input::test_vec(TEST_INPUT);
        assert_eq!(super::part_one(&x), SOLUTION_ONE);
    }

    #[test]
    fn part_two() {
        let x = input::test_vec(TEST_INPUT);
        assert_eq!(super::part_two(&x), SOLUTION_TWO);
    }
}
