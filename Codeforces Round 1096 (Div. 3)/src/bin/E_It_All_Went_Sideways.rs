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
    let a: Vec<usize> = (0..n).map(|_| next(tokens)).collect();

    let mut result: usize = a.iter().sum();
    // 从后往前找最长后缀最小值连续段
    let mut suff_min = usize::MAX;
    let mut max_len = 0usize;
    let mut current_len = 0usize;

    for x in a.into_iter().rev() {
        if x < suff_min {
            suff_min = x;
            current_len = 1;
        } else {
            current_len += 1;
        }

        max_len = max_len.max(current_len);
        result -= suff_min;
    }

    result += max_len - 1;

    println!("{result}");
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
