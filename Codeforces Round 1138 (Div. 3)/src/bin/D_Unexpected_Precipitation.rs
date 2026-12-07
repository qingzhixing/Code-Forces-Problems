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
    let x: Vec<i64> = (0..n).map(|_| next(tokens)).collect();
    let y: Vec<i64> = (0..n).map(|_| next(tokens)).collect();

    // dp[i] 表示从 i 到 n - 1 能达到的最大 左 - 右 差值
    let mut dp = vec![0i64; n + 1];
    dp[n] = 0;
    for i in (0..n).rev() {
        let delta = x[i] - y[i];
        dp[i] = (-dp[i + 1]).max(delta + dp[i + 1]);
    }

    if dp[0] > 0 {
        println!("Sunny");
    } else if dp[0] == 0 {
        println!("Draw");
    } else {
        println!("Aubrey");
    }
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
