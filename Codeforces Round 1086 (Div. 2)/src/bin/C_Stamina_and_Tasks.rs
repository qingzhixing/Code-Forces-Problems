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
    let mut c = vec![0f64; n];
    let mut p = vec![0f64; n];
    for i in 0..n {
        c[i] = next(tokens);
        p[i] = next(tokens);
    }

    // dp[i]: i ~ n - 1, 能拿到的得分
    let mut dp = vec![0f64; n + 1];
    for i in (0..n).rev() {
        dp[i] = dp[i + 1].max(c[i] + (1. - p[i] / 100.) * dp[i + 1]);
    }

    println!("{}", dp[0]);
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
