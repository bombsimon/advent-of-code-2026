#![allow(dead_code)]
use std::fs::File;
use std::io::{BufRead, BufReader, Write, stdin, stdout};

pub fn raw_file_for_day(day: i32) -> String {
    let input_file = format!("input/day{:02}", day);

    std::fs::read_to_string(input_file).unwrap()
}

pub fn file_for_day(day: i32) -> Vec<String> {
    let input_file = format!("input/day{:02}", day);
    let f = File::open(input_file).unwrap();
    let r = BufReader::new(f);

    r.lines().map_while(Result::ok).collect()
}

pub fn print_and_wait(print: String) {
    println!("{}", print);
    print!("❯ PRESS ENTER TO CONTINUE...");
    wait();
}

pub fn wait() {
    let mut s = String::new();
    let _ = stdout().flush();
    stdin()
        .read_line(&mut s)
        .expect("Did not enter a correct string");
}

#[cfg(test)]
pub fn test_vec(s: &str) -> Vec<String> {
    s.lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.to_string())
        .collect::<Vec<_>>()
}

#[cfg(test)]
pub fn test_vec_raw(s: &str, skip: usize) -> String {
    s.lines()
        .skip(skip)
        .map(|l| l.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}
