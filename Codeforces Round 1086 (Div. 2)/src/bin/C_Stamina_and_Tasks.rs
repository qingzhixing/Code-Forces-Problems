use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(token: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(token).as_bytes().to_vec()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let mut c = vec![0f64; n];
    let mut p = vec![0f64; n];
    for i in 0..n {
        c[i] = next(tokens);
        p[i] = next(tokens);
    }
    let c = c;
    let p = p;
    let mut dp = vec![0f64; n + 1];
    for i in (0..n).rev() {
        dp[i] = dp[i + 1].max(dp[i + 1] * (1. - p[i] / 100.) + c[i]);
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
