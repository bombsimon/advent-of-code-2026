use crate::input;
use std::collections::BTreeMap;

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

    dbg!(&serieses);

    let mut count = 0;
    for series in serieses {
        let shortest_for_series = find_shortest(&series);
        dbg!(&series);
        count += dbg!(check_repeats(&series));
    }

    /*
    dbg!(check_repeats(&[
        Color::Red,
        Color::Green,
        Color::Blue,
        Color::Red,
        Color::Green,
        Color::Blue,
        Color::Red,
        Color::Green,
        Color::Blue,
    ]));
    */

    count as i64
}

fn part_two(_input: Vec<String>) -> i64 {
    0
}

#[derive(Debug, Eq, PartialEq)]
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
    let mut delays: BTreeMap<_, std::slice::Iter<'_, Color>> = BTreeMap::new();
    for (i, c) in colors.iter().enumerate() {
        delays.retain(|_, iter| iter.next() == Some(c));
        delays.insert(i + 1, colors.iter());
    }

    delays.into_keys().next().unwrap()
}

fn find_shortest(color: &[Color]) -> usize {
    let shortest = usize::MAX;

    let unknowns = color
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            if matches!(c, Color::Unknown) {
                Some(i)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    dbg!(&unknowns);

    for color in [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ] {
        for i in unknowns {}
    }

    shortest
}

#[cfg(test)]
mod tests {
    use crate::input;

    static SOLUTION_ONE: i64 = 16;
    static SOLUTION_TWO: i64 = 0;
    static TEST_INPUT: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

    #[test]
    fn part_one() {
        let x = input::test_vec(TEST_INPUT);
        assert_eq!(super::part_one(x), SOLUTION_ONE);
    }

    #[test]
    fn part_two() {
        let x = input::test_vec(TEST_INPUT);
        assert_eq!(super::part_two(x), SOLUTION_TWO);
    }
}
