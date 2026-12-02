use crate::input;

pub fn solve() {
    let x = input::raw_file_for_day(2);

    println!("Solution part 1: {}", part_one(x.trim_end()));
    println!("Solution part 2: {}", part_two(x.trim_end()));
}

// Order here matters because we sort by the longest distance.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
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
            c => unreachable!("{c}"),
        }
    }
}

impl Color {
    fn distance_to(&self, other: &Self) -> i64 {
        match (self, other) {
            (Color::Red, Color::Orange) => 1,
            (Color::Red, Color::Yellow) => 2,
            (Color::Red, Color::Green) => 3,
            (Color::Red, Color::Blue) => 4,
            (Color::Red, Color::Violet) => 5,
            (Color::Red, Color::Red) => 6,
            (Color::Orange, Color::Yellow) => 1,
            (Color::Orange, Color::Green) => 2,
            (Color::Orange, Color::Blue) => 3,
            (Color::Orange, Color::Violet) => 4,
            (Color::Orange, Color::Red) => 5,
            (Color::Orange, Color::Orange) => 6,
            (Color::Yellow, Color::Green) => 1,
            (Color::Yellow, Color::Blue) => 2,
            (Color::Yellow, Color::Violet) => 3,
            (Color::Yellow, Color::Red) => 4,
            (Color::Yellow, Color::Orange) => 5,
            (Color::Yellow, Color::Yellow) => 6,
            (Color::Green, Color::Blue) => 1,
            (Color::Green, Color::Violet) => 2,
            (Color::Green, Color::Red) => 3,
            (Color::Green, Color::Orange) => 4,
            (Color::Green, Color::Yellow) => 5,
            (Color::Green, Color::Green) => 6,
            (Color::Blue, Color::Violet) => 1,
            (Color::Blue, Color::Red) => 2,
            (Color::Blue, Color::Orange) => 3,
            (Color::Blue, Color::Yellow) => 4,
            (Color::Blue, Color::Green) => 5,
            (Color::Blue, Color::Blue) => 6,
            (Color::Violet, Color::Red) => 1,
            (Color::Violet, Color::Orange) => 2,
            (Color::Violet, Color::Yellow) => 3,
            (Color::Violet, Color::Green) => 4,
            (Color::Violet, Color::Blue) => 5,
            (Color::Violet, Color::Violet) => 6,
        }
    }
}

fn part_one(input: &str) -> i64 {
    let chars = input.chars().map(Into::into).collect::<Vec<Color>>();
    let init = Color::Red.distance_to(&chars[0]);

    chars
        .windows(2)
        .fold(init, |acc, pair| acc + pair[0].distance_to(&pair[1]))
}

fn part_two(input: &str) -> i64 {
    let mut chars = input.chars().map(Into::into).collect::<Vec<Color>>();
    chars.sort();

    let init = Color::Red.distance_to(&chars[0]);

    chars
        .windows(2)
        .fold(init, |acc, pair| acc + pair[0].distance_to(&pair[1]))
}

#[cfg(test)]
mod tests {
    use crate::input;

    static SOLUTION_ONE: i64 = 16;
    static TEST_INPUT: &str = r#"obbvb"#;

    static PART_TWO: [(&str, i64); 3] = [
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    #[test]
    fn part_one() {
        let x = input::test_vec_raw(TEST_INPUT, 0);
        assert_eq!(super::part_one(&x), SOLUTION_ONE);
    }

    #[test]
    fn part_two() {
        for (input, expected) in PART_TWO {
            let x = input::test_vec_raw(input, 0);
            assert_eq!(super::part_two(&x), expected);
        }
    }
}
