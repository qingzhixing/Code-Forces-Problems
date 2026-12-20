use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};
use std::{println, vec};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<char> {
    tokens.next().unwrap().chars().collect()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn factor_count(x: usize) -> usize {
    if x == 0 {
        return 1;
    }
    let mut count = 0usize;
    let mut factor = 1usize;
    while factor <= x / factor {
        if x % factor == 0 {
            count += 1;
            if factor * factor < x {
                count += 1;
            }
        }
        factor += 1;
    }
    count
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let x: usize = next(tokens);
    let y: usize = next(tokens);
    let ans = factor_count(x.abs_diff(y));
    println!("{ans}");
    println!("{}{}", "1 ".repeat(x), "-1 ".repeat(y));
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let t: usize = next(&mut tokens);
    for _ in 0..t {
        solution(&mut tokens);
    }
}
