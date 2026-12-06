use std::{collections::HashSet, fmt::Debug};

use itertools::Itertools;

use crate::input;

pub fn solve() {
    let x = input::raw_file_for_day(5);

    println!("Solution part 1: {}", part_one(&x));
    println!("Solution part 2: {}", part_two(&x));
}

#[derive(Eq, PartialEq, Hash)]
enum Button {
    Literal(i64),
    Mul(i64),
    Div(i64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Literal(n) => write!(f, "{n}"),
            Button::Mul(n) => write!(f, "*{n}"),
            Button::Div(n) => write!(f, "/{n}"),
            Button::Replace(a, b) => write!(f, "{a}->{b}"),
            Button::Oct => write!(f, "Oct"),
            Button::Bksp => write!(f, "Bksp"),
        }
    }
}

fn part_one(input: &str) -> i64 {
    let buttons = input
        .split_whitespace()
        .map(|b| b.replace("[", "").replace("]", ""))
        .map(|b| match b.as_str() {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ => {
                if let Ok(n) = b.parse::<i64>() {
                    return Button::Literal(n);
                }

                let range = b.split("->").collect::<Vec<_>>();
                if let [a, b] = range[..] {
                    return Button::Replace(a.to_string(), b.to_string());
                }

                let sig = b.chars().next().unwrap();
                let n = b.replace(sig, "").parse::<i64>().unwrap();

                match sig {
                    '*' => Button::Mul(n),
                    '/' => Button::Div(n),
                    _ => unreachable!("instruction unclear: {b}"),
                }
            }
        })
        .collect::<Vec<_>>();

    let button_sequences = buttons
        .iter()
        .combinations_with_replacement(3)
        .collect::<Vec<_>>();
    let mut combinations: HashSet<i64> = HashSet::new();

    for buttons in button_sequences {
        let perms = buttons
            .iter()
            .permutations(buttons.len())
            .collect::<Vec<_>>();

        for perm in perms {
            let mut display = 0;
            for b in perm {
                display = match b {
                    Button::Literal(n) => format!("{display}{n}").parse().unwrap(),
                    Button::Mul(n) => display * n,
                    Button::Div(n) => display / n,
                    Button::Replace(a, b) => format!("{display}").replace(a, b).parse().unwrap(),
                    Button::Oct => format!("{display:o}").parse().unwrap(),
                    Button::Bksp => display / 10,
                };
            }

            combinations.insert(display);
        }
    }

    combinations.iter().sum()
}

fn part_two(_input: &str) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use crate::input;

    static SOLUTION_ONE: i64 = 4268;
    static SOLUTION_TWO: i64 = 35332647;
    static TEST_INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn part_one() {
        let x = input::test_vec_raw(TEST_INPUT, 0);
        assert_eq!(super::part_one(&x), SOLUTION_ONE);
    }

    #[test]
    fn part_two() {
        let x = input::test_vec_raw(TEST_INPUT, 0);
        assert_eq!(super::part_two(&x), SOLUTION_TWO);
    }
}
