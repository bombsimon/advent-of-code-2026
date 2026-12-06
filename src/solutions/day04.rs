use crate::input;
use std::collections::HashSet;

pub fn solve() {
    let x = input::file_for_day(4);

    println!("Solution part 1: {}", part_one(x.clone()));
    println!("Solution part 2: {}", part_two(x));
}

fn part_one(input: Vec<String>) -> i64 {
    let serieses = input
        .iter()
        .map(|line| line.chars().map(Into::into).collect::<Vec<Color>>())
        .collect::<Vec<_>>();

    let mut count = 0;
    for series in serieses {
        count += check_repeats(&series);
    }

    count as i64
}

fn part_two(input: Vec<String>) -> i64 {
    let single = input
        .join("")
        .chars()
        .map(Into::into)
        .collect::<Vec<Color>>();

    check_repeats(&single) as i64
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Unknown,
            other => unreachable!("{other}"),
        }
    }
}

fn check_repeats(colors: &[Color]) -> usize {
    'CHUNK: for i in 1..colors.len() {
        let mut chunks = colors.chunks(i);
        let candidate = chunks.next().unwrap();

        for (idx, color) in candidate.iter().enumerate() {
            let mut uniques = chunks
                .clone()
                .filter_map(|chunk| chunk.get(idx))
                .collect::<HashSet<_>>();

            // We need to insert ourselves too
            uniques.insert(color);

            // More than one unique other than Unknown.
            if uniques
                .iter()
                .filter(|c| !matches!(c, Color::Unknown))
                .collect::<HashSet<_>>()
                .len()
                > 1
            {
                continue 'CHUNK;
            }
        }

        return i;
    }

    colors.len()
}

#[cfg(test)]
mod tests {
    use crate::input;

    static SOLUTION_ONE: i64 = 16;
    static SOLUTION_TWO: i64 = 16;
    static TEST_INPUT_ONE: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;
    static TEST_INPUT_TWO: &str = r#"rro??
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
?r??v?r"#;

    #[test]
    fn part_one() {
        let x = input::test_vec(TEST_INPUT_ONE);
        assert_eq!(super::part_one(x), SOLUTION_ONE);
    }

    #[test]
    fn part_two() {
        let x = input::test_vec(TEST_INPUT_TWO);
        assert_eq!(super::part_two(x), SOLUTION_TWO);
    }
}
