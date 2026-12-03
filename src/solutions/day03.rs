use crate::input;

pub fn solve() {
    let x = input::file_for_day(3);

    println!("Solution part 1: {}", part_one(&x));
    println!("Solution part 2: {}", part_two(&x));
}

fn part_one(input: &[String]) -> i64 {
    let grid = input
        .iter()
        .map(|line| line.trim().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let width = grid.len();
    let height = grid.first().map(|l| l.len()).unwrap_or(0);
    let mut count = 0;

    for (i, row) in grid.iter().enumerate() {
        if i >= height - 1 {
            continue;
        }

        for (j, col) in row.iter().enumerate() {
            if j >= width - 1 {
                continue;
            }

            if *col == '#' {
                count_squares(&mut count, &grid, width, height, i, j, false);
            }
        }
    }

    count
}

fn part_two(input: &[String]) -> i64 {
    let grid = input
        .iter()
        .map(|line| line.trim().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let width = grid.len();
    let height = grid.first().map(|l| l.len()).unwrap_or(0);
    let mut count = 0;

    for (i, row) in grid.iter().take(height - 1).enumerate() {
        for (j, col) in row.iter().take(width - 1).enumerate() {
            if *col == '#' {
                count_squares(&mut count, &grid, width, height, i, j, true);
            }
        }
    }

    count
}

fn count_squares(
    count: &mut i64,
    grid: &[Vec<char>],
    width: usize,
    height: usize,
    i: usize,
    j: usize,
    check_rotated: bool,
) {
    // Only check current row or also other rows.
    let i_end = if check_rotated { height - 1 } else { i };

    for i2 in i..=i_end {
        for j2 in j + 1..width {
            if grid[i2][j2] != '#' {
                continue;
            }

            let i_diff = i2 - i;
            let j_diff = j2 - j;

            if i + j_diff >= height || i2 + j_diff >= height || i_diff > j || i_diff > j2 {
                continue;
            }

            if grid[i + j_diff][j - i_diff] == '#' && grid[i2 + j_diff][j2 - i_diff] == '#' {
                *count += 1;
            }
        }
    }
}

#[allow(dead_code)]
fn visualize_grid(m: &[Vec<char>], mark: &[(usize, usize)]) {
    for (i, row) in m.iter().enumerate() {
        for (j, col) in row.iter().enumerate() {
            if mark.contains(&(i, j)) {
                print!("X");
            } else {
                print!("{col}");
            }
        }

        println!();
    }
}

#[cfg(test)]
mod tests {
    use crate::input;

    static PART_ONE: [(&str, i64); 3] = [
        (
            r#".#..#
               .....
               .....
               .#..#
               ....."#,
            1,
        ),
        (
            r#"#.#.#
               .....
               #.#.#
               .....
               #.#.#"#,
            5,
        ),
        (
            r#"#####
               #####
               #####
               #####
               #####"#,
            30,
        ),
    ];

    static PART_TWO: [(&str, i64); 4] = [
        (
            r#".#...
            #.#..
            .#...
            .....
            ....."#,
            1,
        ),
        (
            r#".#...
            ....#
            .....
            #....
            ...#."#,
            1,
        ),
        (
            r#"#.###
            .##.#
            ##.##
            .#.#.
            .##.#"#,
            5,
        ),
        (
            r#"#######
            #######
            #######
            #######
            #######
            #######
            #######"#,
            196,
        ),
    ];

    #[test]
    fn part_one() {
        for (input, expected) in PART_ONE {
            let x = input::test_vec(input);
            assert_eq!(super::part_one(&x), expected);
        }
    }

    #[test]
    fn part_two() {
        for (input, expected) in PART_TWO {
            let x = input::test_vec(input);
            assert_eq!(super::part_two(&x), expected);
        }
    }
}
