use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<char> {
    tokens.next().unwrap().chars().collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let x: usize = next(tokens);
    let y: usize = next(tokens);
    let mut a: Vec<usize> = (0..n).map(|_| next(tokens)).collect();
    let mid: Vec<usize> = a.drain(x..y).collect();
    let (mid_min_idx, &mid_min_val) = mid.iter().enumerate().min_by_key(|&(_, x)| x).unwrap();
    let left_end = match a.iter().position(|&x| x > mid_min_val) {
        Some(pos) => pos,
        None => a.len(),
    };

    for i in 0..left_end {
        print!("{} ", a[i]);
    }

    for i in 0..mid.len() {
        print!("{} ", mid[(i + mid_min_idx) % mid.len()]);
    }

    for i in left_end..a.len() {
        print!("{} ", a[i]);
    }

    println!("");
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
