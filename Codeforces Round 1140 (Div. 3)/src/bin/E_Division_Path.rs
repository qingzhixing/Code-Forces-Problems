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

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let points: Vec<(usize, usize)> = (0..n).map(|_| (next(tokens), next(tokens))).collect();
    let max_x = points.iter().map(|&(x, _)| x).max().unwrap();
    let max_y = points.iter().map(|&(_, y)| y).max().unwrap();

    // cnt[x][y]
    let mut cnt = vec![vec![0usize; max_y + 1]; max_x + 1];
    for (x, y) in points {
        cnt[x][y] += 1;
    }

    // dp[x][y] = 统计 (0, 0) 到 (x, y) 的最大单调链长度
    let mut dp = vec![0usize; max_x + 1];
    for y in 1..=max_y {
        for x in 1..=max_x {
            // dp[x][y] = max(dp[x-1][y], dp[x][y-1]) + cnt[x][y]
            dp[x] = dp[x].max(dp[x - 1]) + cnt[x][y];
        }
    }

    println!("{}", dp[max_x]);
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
