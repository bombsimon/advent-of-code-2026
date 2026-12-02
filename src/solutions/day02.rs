use crate::input;

pub fn solve() {
    let x = input::raw_file_for_day(2);

    println!("Solution part 1: {}", part_one(x.trim_end()));
    println!("Solution part 2: {}", part_two(x.trim_end()));
}

// Order here matters because we sort by the longest distance.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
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
    fn value(&self) -> i64 {
        (6 - *self as i64) % 6
    }

    fn distance_to(&self, other: &Self) -> i64 {
        (*other as i64 + 5 - *self as i64) % 6 + 1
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
    chars.sort_by_key(|k| k.value());

    let init = Color::Red.distance_to(&chars[0]);

    chars
        .windows(2)
        .fold(init, |acc, pair| acc + pair[0].distance_to(&pair[1]))
}

#[cfg(test)]
mod tests {
    use crate::input;

    static PART_ONE: [(&str, i64); 4] = [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    static PART_TWO: [(&str, i64); 3] = [
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    #[test]
    fn part_one() {
        for (input, expected) in PART_ONE {
            let x = input::test_vec_raw(input, 0);
            assert_eq!(super::part_one(&x), expected);
        }
    }

    #[test]
    fn part_two() {
        for (input, expected) in PART_TWO {
            let x = input::test_vec_raw(input, 0);
            assert_eq!(super::part_two(&x), expected);
        }
    }
}
