use std::collections::VecDeque;
use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).as_bytes().to_vec()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let a: Vec<u64> = next_list(tokens, n);

    // 判断有解性
    if a.windows(2).any(|w| w[0].abs_diff(w[1]) > 1) {
        println!("-1");
        return;
    }

    let mut ans = 0usize;
    for i in 0..n {
        let from_left = i > 0 && a[i - 1] + 1 == a[i];
        let from_right = i + 1 < n && a[i + 1] + 1 == a[i];
        if !from_left && !from_right {
            ans += 1;
        }
    }

    println!("{ans}");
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
